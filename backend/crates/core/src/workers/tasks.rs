//! Menjalankan pekerjaan berat di bawah lease, sehingga selalu berhenti sebelum file dihapus.
//!
//! Cleanup tidak menyentuh workspace selama lease masih berlaku. Sebaliknya, pekerjaan berhenti
//! ketika job berakhir, dibatalkan, atau lease tidak bisa diperpanjang.

use std::{future::Future, path::PathBuf, time::Duration};

use sqlx::PgPool;
use tokio::time::{Instant, MissedTickBehavior, timeout};
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

use crate::{
    errors::AppError,
    repositories::{
        jobs,
        tasks::{self as repo, NewOutput, TaskRow},
    },
    services::jobs::ensure_active,
    storage::JobStorage,
};

/// Lease harus lebih lama dari `STALE_AFTER + GRACE`, supaya pekerjaan yang terputus dari
/// database sudah mati ketika cleanup boleh mengambil workspace-nya.
#[derive(Debug, Clone, Copy)]
pub struct Timing {
    pub lease: Duration,
    pub heartbeat: Duration,
    /// Berhenti jika heartbeat tidak berhasil selama ini.
    pub stale_after: Duration,
    /// Kesempatan menutup proses dengan rapi sebelum dihentikan paksa.
    pub grace: Duration,
}

impl Default for Timing {
    fn default() -> Self {
        Self {
            lease: Duration::from_secs(60),
            heartbeat: Duration::from_secs(5),
            stale_after: Duration::from_secs(30),
            grace: Duration::from_secs(10),
        }
    }
}

pub struct TaskWorker {
    pool: PgPool,
    storage: JobStorage,
    id: String,
    timing: Timing,
}

/// Hasil engine di folder kerja yang belum didaftarkan.
pub struct Output {
    pub path: PathBuf,
    pub display_name: String,
    pub mime_type: &'static str,
    pub page_count: Option<u32>,
    /// ZIP berisi semua hasil, bukan hasil tersendiri.
    pub is_archive: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Completed,
    Failed,
    /// Job berakhir lebih dulu; tidak ada hasil yang didaftarkan.
    Stopped,
}

impl TaskWorker {
    pub fn new(pool: PgPool, storage: JobStorage, timing: Timing) -> Self {
        Self {
            pool,
            storage,
            id: format!("worker-{}", Uuid::new_v4()),
            timing,
        }
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub async fn claim(&self) -> Result<Option<TaskRow>, AppError> {
        repo::fail_exhausted(&self.pool).await?;
        repo::claim(&self.pool, &self.id, self.timing.lease).await
    }

    /// Menjalankan `work` dan mendaftarkan hasilnya secara atomik. `work` harus berhenti saat
    /// token dibatalkan; jika tidak, future-nya dibuang setelah masa tenggang.
    pub async fn run<F, W>(&self, task: &TaskRow, work: W) -> Result<Outcome, AppError>
    where
        W: FnOnce(CancellationToken) -> F,
        F: Future<Output = Result<Vec<Output>, AppError>>,
    {
        let cancel = CancellationToken::new();
        let result = {
            let work = work(cancel.clone());
            tokio::pin!(work);
            tokio::select! {
                result = &mut work => Some(result),
                () = self.until_lost(task) => {
                    cancel.cancel();
                    let _ = timeout(self.timing.grace, &mut work).await;
                    None
                }
            }
        };
        match result {
            Some(Ok(outputs)) => match self.publish(task, outputs).await {
                Ok(()) => Ok(Outcome::Completed),
                Err(
                    AppError::JobExpired
                    | AppError::JobCancelled
                    | AppError::JobLocked
                    | AppError::NotFound,
                ) => self.stop(task).await,
                Err(error) => self.fail(task, &error).await,
            },
            Some(Err(error)) => self.fail(task, &error).await,
            None => self.stop(task).await,
        }
    }

    /// Selesai ketika pekerjaan tidak boleh dilanjutkan.
    async fn until_lost(&self, task: &TaskRow) {
        let started = Instant::now();
        let deadline = started
            + (task.deadline - task.server_time)
                .to_std()
                .unwrap_or_default();
        let mut confirmed = started;
        let mut ticks = tokio::time::interval(self.timing.heartbeat);
        ticks.set_missed_tick_behavior(MissedTickBehavior::Delay);
        loop {
            let give_up = deadline.min(confirmed + self.timing.stale_after);
            let beat = async {
                ticks.tick().await;
                let sent = Instant::now();
                let kept = repo::heartbeat(&self.pool, task, &self.id, self.timing.lease).await;
                (sent, kept)
            };
            match tokio::time::timeout_at(give_up, beat).await {
                Err(_) | Ok((_, Ok(false))) => return,
                // Dihitung dari sebelum query, karena lease dimulai di sisi database.
                Ok((sent, Ok(true))) => confirmed = sent,
                Ok((_, Err(error))) => {
                    tracing::warn!(task_id = %task.id, detail = %error, "heartbeat failed");
                }
            }
        }
    }

    async fn publish(&self, task: &TaskRow, outputs: Vec<Output>) -> Result<(), AppError> {
        let mut tx = self.pool.begin().await?;
        // Lock ini membuat cleanup dan pendaftaran hasil tidak mungkin bersamaan.
        let job = jobs::lock(&mut tx, task.job_id).await?;
        ensure_active(&job)?;
        if job.status != "processing" || !repo::close(&mut tx, task, &self.id, "succeeded").await? {
            return Err(AppError::JobLocked);
        }
        let mut stored_files = Vec::with_capacity(outputs.len());
        for (index, output) in outputs.iter().enumerate() {
            let (stored, size) = self
                .storage
                .accept_output(task.job_id, &output.path)
                .await?;
            let row = NewOutput {
                display_name: &output.display_name,
                internal_name: &stored.internal_name,
                relative_path: &stored.relative_path,
                mime_type: output.mime_type,
                size_bytes: size as i64,
                sort_order: index as i32,
                page_count: output.page_count.map(|pages| pages as i32),
                role: if output.is_archive {
                    "archive"
                } else {
                    "output"
                },
            };
            repo::insert_output(&mut tx, task.job_id, row).await?;
            stored_files.push(stored);
        }
        repo::finish_job(&mut tx, task.job_id, "completed", None).await?;
        // Pemindahan file bisa memakan waktu, jadi expiry diperiksa sekali lagi.
        ensure_active(&jobs::lock(&mut tx, task.job_id).await?)?;
        tx.commit().await?;
        for stored in stored_files {
            stored.keep();
        }
        Ok(())
    }

    async fn stop(&self, task: &TaskRow) -> Result<Outcome, AppError> {
        let mut connection = self.pool.acquire().await?;
        repo::close(&mut connection, task, &self.id, "cancelled").await?;
        Ok(Outcome::Stopped)
    }

    async fn fail(&self, task: &TaskRow, error: &AppError) -> Result<Outcome, AppError> {
        tracing::warn!(task_id = %task.id, code = error.code(), detail = %error, "task failed");
        let mut tx = self.pool.begin().await?;
        jobs::lock(&mut tx, task.job_id).await?;
        if repo::close(&mut tx, task, &self.id, "failed").await? {
            let detail = (error.code(), error.public_message());
            repo::finish_job(&mut tx, task.job_id, "failed", Some((detail.0, &detail.1))).await?;
        }
        tx.commit().await?;
        Ok(Outcome::Failed)
    }
}
