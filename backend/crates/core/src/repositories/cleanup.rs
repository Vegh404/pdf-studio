use std::time::Duration;

use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::errors::AppError;

#[derive(Debug, Clone, Copy, FromRow)]
pub struct Claim {
    pub id: Uuid,
    /// Sekaligus nomor klaim: hanya pemegang nomor terakhir yang boleh menutup job.
    pub cleanup_attempts: i32,
}

/// Menutup job yang lewat waktu dan membatalkan task yang belum berjalan. Setelah ini tidak ada
/// task baru yang bisa diambil dan tidak ada hasil yang bisa didaftarkan.
pub async fn expire_due(pool: &PgPool) -> Result<u64, AppError> {
    let mut tx = pool.begin().await?;
    let expired: Vec<Uuid> = sqlx::query_scalar(
        "UPDATE processing_jobs
         SET status = 'expired',
             outcome = CASE WHEN status IN ('completed', 'failed') THEN status ELSE 'expired' END
         WHERE id IN (
             SELECT id FROM processing_jobs
             WHERE status IN ('created', 'uploading', 'queued', 'processing', 'completed', 'failed')
               AND COALESCE(expires_at, abandon_at) <= now()
             ORDER BY id
             FOR UPDATE SKIP LOCKED)
         RETURNING id",
    )
    .fetch_all(&mut *tx)
    .await?;
    sqlx::query(
        "UPDATE job_tasks t SET status = 'cancelled', finished_at = now()
         FROM processing_jobs j
         WHERE j.id = t.job_id AND t.status = 'queued'
           AND j.status IN ('expired', 'cancelled', 'cleaning')",
    )
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(expired.len() as u64)
}

/// Mengambil satu job untuk dibersihkan. Job yang prosesnya masih memegang lease dilewati.
/// `cleanup_next_attempt_at` menjadi lease klaim, jadi worker yang mati akan digantikan.
pub async fn claim(pool: &PgPool, lease: Duration) -> Result<Option<Claim>, AppError> {
    Ok(sqlx::query_as(
        "UPDATE processing_jobs
         SET status = 'cleaning', cleanup_status = 'running',
             cleanup_attempts = cleanup_attempts + 1,
             cleanup_next_attempt_at = now() + make_interval(secs => $1)
         WHERE id = (
             SELECT j.id FROM processing_jobs j
             WHERE j.status IN ('expired', 'cancelled', 'cleaning')
               AND (j.cleanup_next_attempt_at IS NULL OR j.cleanup_next_attempt_at <= now())
               AND NOT EXISTS (
                   SELECT 1 FROM job_tasks t
                   WHERE t.job_id = j.id AND t.status = 'running' AND t.lease_until > now())
             ORDER BY j.cleanup_next_attempt_at NULLS FIRST, j.created_at
             LIMIT 1
             FOR UPDATE OF j SKIP LOCKED)
         RETURNING id, cleanup_attempts",
    )
    .bind(lease.as_secs_f64())
    .fetch_optional(pool)
    .await?)
}

/// Dipanggil hanya setelah workspace dipastikan hilang. Yang tersisa hanya data anonim.
/// Mengembalikan `false` jika klaim sudah berpindah ke worker lain.
pub async fn finish(pool: &PgPool, claim: Claim) -> Result<bool, AppError> {
    let mut tx = pool.begin().await?;
    let owned = sqlx::query(
        "UPDATE processing_jobs j
         SET status = 'cleaned', cleanup_status = 'done', cleaned_at = now(),
             access_token_hash = NULL, cleanup_next_attempt_at = NULL, cleanup_last_error = NULL,
             error_message = NULL, error_params = NULL,
             metadata = (
                 SELECT jsonb_build_object(
                     'input_files', count(*) FILTER (WHERE file_role = 'input'),
                     'input_bytes', COALESCE(sum(size_bytes) FILTER (WHERE file_role = 'input'), 0),
                     'output_files', count(*) FILTER (WHERE file_role = 'output'),
                     'output_bytes', COALESCE(sum(size_bytes) FILTER (WHERE file_role = 'output'), 0))
                 FROM job_files WHERE job_id = j.id)
         WHERE id = $1 AND status = 'cleaning' AND cleanup_attempts = $2",
    )
    .bind(claim.id)
    .bind(claim.cleanup_attempts)
    .execute(&mut *tx)
    .await?
    .rows_affected()
        == 1;
    if owned {
        for sql in [
            "DELETE FROM job_files WHERE job_id = $1",
            "DELETE FROM job_tasks WHERE job_id = $1",
            "DELETE FROM processing_events WHERE job_id = $1",
        ] {
            sqlx::query(sql).bind(claim.id).execute(&mut *tx).await?;
        }
    }
    tx.commit().await?;
    Ok(owned)
}

/// `error` harus aman dibaca admin: tanpa path, nama file, atau isi dokumen.
pub async fn schedule_retry(
    pool: &PgPool,
    claim: Claim,
    delay: Duration,
    error: &str,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE processing_jobs
         SET cleanup_status = 'retry', cleanup_last_error = $3,
             cleanup_next_attempt_at = now() + make_interval(secs => $4)
         WHERE id = $1 AND status = 'cleaning' AND cleanup_attempts = $2",
    )
    .bind(claim.id)
    .bind(claim.cleanup_attempts)
    .bind(error)
    .bind(delay.as_secs_f64())
    .execute(pool)
    .await?;
    Ok(())
}

/// Dari daftar ini, job mana yang foldernya masih menjadi urusan alur cleanup biasa.
pub async fn still_tracked(pool: &PgPool, ids: &[Uuid]) -> Result<Vec<Uuid>, AppError> {
    Ok(sqlx::query_scalar(
        "SELECT id FROM processing_jobs WHERE id = ANY($1) AND status <> 'cleaned'",
    )
    .bind(ids)
    .fetch_all(pool)
    .await?)
}

/// Menghapus catatan anonim dan heartbeat yang sudah lama.
pub async fn purge_old_records(pool: &PgPool, keep_days: i32) -> Result<(), AppError> {
    sqlx::query(
        "DELETE FROM processing_jobs
         WHERE status = 'cleaned' AND cleaned_at < now() - make_interval(days => $1)",
    )
    .bind(keep_days)
    .execute(pool)
    .await?;
    sqlx::query("DELETE FROM worker_heartbeats WHERE last_seen_at < now() - interval '1 day'")
        .execute(pool)
        .await?;
    sqlx::query("DELETE FROM admin_sessions WHERE expires_at < now() - interval '1 day'")
        .execute(pool)
        .await?;
    sqlx::query("DELETE FROM admin_activity_logs WHERE created_at < now() - interval '180 days'")
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn heartbeat(
    pool: &PgPool,
    worker_id: &str,
    kind: &str,
    succeeded: bool,
) -> Result<(), AppError> {
    sqlx::query(
        "INSERT INTO worker_heartbeats (worker_id, kind, last_success_at)
         VALUES ($1, $2, CASE WHEN $3 THEN now() END)
         ON CONFLICT (worker_id) DO UPDATE
         SET last_seen_at = now(),
             last_success_at = COALESCE(EXCLUDED.last_success_at, worker_heartbeats.last_success_at)",
    )
    .bind(worker_id)
    .bind(kind)
    .bind(succeeded)
    .execute(pool)
    .await?;
    Ok(())
}

#[derive(Debug, FromRow)]
pub struct Health {
    /// Ada worker yang menyelesaikan putaran tanpa error baru-baru ini.
    pub worker_alive: bool,
    /// Job yang filenya masih ada jauh setelah waktunya habis.
    pub overdue: i64,
    /// Job yang penghapusannya gagal berulang kali.
    pub failing: i64,
}

pub async fn health(
    pool: &PgPool,
    kind: &str,
    alive_within: Duration,
    overdue_after: Duration,
    failing_attempts: i32,
) -> Result<Health, AppError> {
    Ok(sqlx::query_as(
        "SELECT
             EXISTS (SELECT 1 FROM worker_heartbeats
                     WHERE kind = $1 AND last_success_at > now() - make_interval(secs => $2))
                 AS worker_alive,
             count(*) FILTER (WHERE COALESCE(expires_at, abandon_at)
                              < now() - make_interval(secs => $3)) AS overdue,
             count(*) FILTER (WHERE cleanup_attempts >= $4) AS failing
         FROM processing_jobs WHERE status <> 'cleaned'",
    )
    .bind(kind)
    .bind(alive_within.as_secs_f64())
    .bind(overdue_after.as_secs_f64())
    .bind(failing_attempts)
    .fetch_one(pool)
    .await?)
}
