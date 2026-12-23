//! Worker cleanup. PostgreSQL adalah satu-satunya acuan, jadi restart tidak menghilangkan apa pun.

use std::{collections::HashSet, future::Future, time::Duration};

use sqlx::PgPool;
use uuid::Uuid;

use super::MAX_RETENTION_MINUTES;
use crate::{
    errors::AppError,
    repositories::cleanup::{self as repo, Claim},
    storage::JobStorage,
};

const KIND: &str = "cleanup";
/// Waktu maksimal menghapus satu workspace sebelum worker lain boleh mengambil alih.
const CLAIM_LEASE: Duration = Duration::from_secs(300);
/// Setelah sebanyak ini gagal, setiap kegagalan dicatat sebagai error untuk alert.
const ALERT_ATTEMPTS: i32 = 5;
const KEEP_RECORDS_DAYS: i32 = 30;
/// Lebih lama dari umur job mana pun, sehingga folder aktif tidak mungkin ikut terhapus,
/// bahkan jika worker tersambung ke database yang salah.
const ORPHAN_AGE: Duration = Duration::from_secs(MAX_RETENTION_MINUTES as u64 * 60 * 2);
const OVERDUE_AFTER: Duration = Duration::from_secs(300);

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub expired: u64,
    pub cleaned: u64,
    pub failed: u64,
    pub orphans: u64,
}

pub struct CleanupWorker {
    pool: PgPool,
    storage: JobStorage,
    id: String,
}

impl CleanupWorker {
    pub fn new(pool: PgPool, storage: JobStorage) -> Self {
        Self {
            pool,
            storage,
            id: format!("cleanup-{}", Uuid::new_v4()),
        }
    }

    /// Berjalan sampai `shutdown` selesai. Putaran yang sedang berjalan dituntaskan lebih dulu.
    pub async fn run(&self, interval: Duration, shutdown: impl Future<Output = ()>) {
        tokio::pin!(shutdown);
        let mut ticks = tokio::time::interval(interval);
        ticks.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            tokio::select! {
                biased;
                () = &mut shutdown => return,
                _ = ticks.tick() => {}
            }
            let result = self.run_once().await;
            match &result {
                Ok(report) if *report == Report::default() => {
                    tracing::debug!("cleanup cycle: nothing to do");
                }
                Ok(report) => tracing::info!(
                    expired = report.expired,
                    cleaned = report.cleaned,
                    failed = report.failed,
                    orphans = report.orphans,
                    "cleanup cycle finished"
                ),
                Err(error) => {
                    tracing::error!(alert = "cleanup_cycle_failed", detail = %error);
                }
            }
            if let Err(error) = repo::heartbeat(&self.pool, &self.id, KIND, result.is_ok()).await {
                tracing::error!(alert = "cleanup_heartbeat_failed", detail = %error);
            }
        }
    }

    /// Satu putaran penuh. Kegagalan satu job tidak menghentikan job lain.
    pub async fn run_once(&self) -> Result<Report, AppError> {
        // Akses ditutup lebih dulu, walaupun storage sedang bermasalah.
        let mut report = Report {
            expired: repo::expire_due(&self.pool).await?,
            ..Report::default()
        };
        self.storage.verify().await?;
        while let Some(claim) = repo::claim(&self.pool, CLAIM_LEASE).await? {
            if self.clean(claim).await? {
                report.cleaned += 1;
            } else {
                report.failed += 1;
            }
        }
        report.orphans = self.remove_orphans().await?;
        repo::purge_old_records(&self.pool, KEEP_RECORDS_DAYS).await?;
        Ok(report)
    }

    async fn clean(&self, claim: Claim) -> Result<bool, AppError> {
        match self.storage.remove_workspace(claim.id).await {
            Ok(()) => repo::finish(&self.pool, claim).await,
            Err(error) => {
                let delay = retry_delay(claim.cleanup_attempts);
                let attempts = claim.cleanup_attempts;
                if attempts >= ALERT_ATTEMPTS {
                    tracing::error!(alert = "cleanup_keeps_failing", job_id = %claim.id, attempts, detail = %error);
                } else {
                    tracing::warn!(job_id = %claim.id, attempts, detail = %error, "cleanup will be retried");
                }
                repo::schedule_retry(&self.pool, claim, delay, &error.to_string()).await?;
                Ok(false)
            }
        }
    }

    /// Folder tanpa job aktif, misalnya karena server mati tepat saat job dibuat.
    async fn remove_orphans(&self) -> Result<u64, AppError> {
        let stale = self.storage.stale_workspaces(ORPHAN_AGE).await?;
        if stale.is_empty() {
            return Ok(0);
        }
        let tracked: HashSet<_> = repo::still_tracked(&self.pool, &stale)
            .await?
            .into_iter()
            .collect();
        let mut removed = 0;
        for id in stale.into_iter().filter(|id| !tracked.contains(id)) {
            match self.storage.remove_workspace(id).await {
                Ok(()) => removed += 1,
                Err(error) => {
                    tracing::error!(alert = "orphan_removal_failed", job_id = %id, detail = %error);
                }
            }
        }
        Ok(removed)
    }
}

/// 30 detik, lalu dua kali lipat setiap gagal, paling lama 15 menit.
fn retry_delay(attempts: i32) -> Duration {
    let doublings = attempts.clamp(1, 6) as u32 - 1;
    Duration::from_secs((30 << doublings).min(900))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CleanupHealth {
    Up,
    /// Worker berjalan, tetapi ada file yang belum berhasil dihapus.
    Degraded,
    /// Tidak ada worker yang berhasil menyelesaikan putaran baru-baru ini.
    Down,
}

pub async fn health(pool: &PgPool, interval: Duration) -> Result<CleanupHealth, AppError> {
    let alive_within = interval * 3 + Duration::from_secs(30);
    let health = repo::health(pool, KIND, alive_within, OVERDUE_AFTER, ALERT_ATTEMPTS).await?;
    Ok(if !health.worker_alive {
        CleanupHealth::Down
    } else if health.overdue > 0 || health.failing > 0 {
        tracing::warn!(
            overdue = health.overdue,
            failing = health.failing,
            "cleanup is behind"
        );
        CleanupHealth::Degraded
    } else {
        CleanupHealth::Up
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retry_delay_grows_and_is_capped() {
        let seconds: Vec<_> = [1, 2, 3, 6, 100].map(|n| retry_delay(n).as_secs()).into();
        assert_eq!(seconds, [30, 60, 120, 900, 900]);
    }
}
