use std::time::Duration;

use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgConnection, PgPool, types::Json};
use uuid::Uuid;

use crate::{errors::AppError, language::Language, models::OcrReport};

const MAX_ATTEMPTS: i32 = 3;

#[derive(Debug, Clone, FromRow)]
pub struct TaskRow {
    pub id: Uuid,
    pub job_id: Uuid,
    pub kind: String,
    pub tool_type: String,
    pub options: serde_json::Value,
    pub language: Language,
    pub attempt: i32,
    pub deadline: DateTime<Utc>,
    pub server_time: DateTime<Utc>,
}

/// Pemanggil sudah mengunci job dan memastikan job masih aktif.
pub async fn enqueue(
    tx: &mut PgConnection,
    job_id: Uuid,
    kind: &str,
    options: &serde_json::Value,
    language: Language,
) -> Result<Uuid, AppError> {
    let id = sqlx::query_scalar(
        "INSERT INTO job_tasks (job_id, kind, options, language) VALUES ($1, $2, $3, $4)
         RETURNING id",
    )
    .bind(job_id)
    .bind(kind)
    .bind(options)
    .bind(language)
    .fetch_one(&mut *tx)
    .await?;
    sqlx::query(
        "UPDATE processing_jobs
         SET status = 'queued', outcome = NULL, started_at = NULL, completed_at = NULL,
             error_code = NULL, error_message = NULL, error_params = NULL
         WHERE id = $1",
    )
    .bind(job_id)
    .execute(tx)
    .await?;
    Ok(id)
}

/// Panjang antrean saat ini.
pub async fn queued(tx: &mut PgConnection) -> Result<i64, AppError> {
    Ok(
        sqlx::query_scalar("SELECT count(*) FROM processing_jobs WHERE status = 'queued'")
            .fetch_one(tx)
            .await?,
    )
}

/// Bagian dari `ids` yang masih menunggu atau sedang diproses.
pub async fn active_jobs(pool: &PgPool, ids: &[Uuid]) -> Result<Vec<Uuid>, AppError> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    Ok(sqlx::query_scalar(
        "SELECT id FROM processing_jobs WHERE id = ANY($1) AND status IN ('queued', 'processing')",
    )
    .bind(ids)
    .fetch_all(pool)
    .await?)
}

/// Mengambil satu task milik job yang masih aktif. Task yang workernya mati diambil ulang.
pub async fn claim(
    pool: &PgPool,
    worker_id: &str,
    lease: Duration,
) -> Result<Option<TaskRow>, AppError> {
    let mut tx = pool.begin().await?;
    let row: Option<TaskRow> = sqlx::query_as(
        "SELECT t.id, t.job_id, t.kind, j.tool_type, t.options, t.language, t.attempt + 1 AS attempt,
                j.expires_at AS deadline, clock_timestamp() AS server_time
         FROM job_tasks t JOIN processing_jobs j ON j.id = t.job_id
         WHERE (t.status = 'queued' OR (t.status = 'running' AND t.lease_until <= now()))
           AND t.attempt < $1
           AND j.status IN ('queued', 'processing') AND j.expires_at > clock_timestamp()
         ORDER BY t.created_at
         LIMIT 1
         FOR UPDATE OF t, j SKIP LOCKED",
    )
    .bind(MAX_ATTEMPTS)
    .fetch_optional(&mut *tx)
    .await?;
    if let Some(row) = &row {
        sqlx::query(
            "UPDATE job_tasks SET status = 'running', worker_id = $2, attempt = $3,
                    lease_until = now() + make_interval(secs => $4)
             WHERE id = $1",
        )
        .bind(row.id)
        .bind(worker_id)
        .bind(row.attempt)
        .bind(lease.as_secs_f64())
        .execute(&mut *tx)
        .await?;
        sqlx::query(
            "UPDATE processing_jobs
             SET status = 'processing', started_at = COALESCE(started_at, now()) WHERE id = $1",
        )
        .bind(row.job_id)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(row)
}

/// Memperpanjang lease. `false` berarti pekerjaan harus dihentikan.
pub async fn heartbeat(
    pool: &PgPool,
    task: &TaskRow,
    worker_id: &str,
    lease: Duration,
) -> Result<bool, AppError> {
    let updated = sqlx::query(
        "UPDATE job_tasks t SET lease_until = now() + make_interval(secs => $4)
         FROM processing_jobs j
         WHERE t.id = $1 AND t.worker_id = $2 AND t.attempt = $3 AND t.status = 'running'
           AND j.id = t.job_id AND j.status = 'processing' AND j.expires_at > clock_timestamp()",
    )
    .bind(task.id)
    .bind(worker_id)
    .bind(task.attempt)
    .bind(lease.as_secs_f64())
    .execute(pool)
    .await?;
    Ok(updated.rows_affected() == 1)
}

/// Menutup task milik worker ini dan melepas lease-nya. `false` jika sudah bukan miliknya.
pub async fn close(
    tx: &mut PgConnection,
    task: &TaskRow,
    worker_id: &str,
    status: &'static str,
) -> Result<bool, AppError> {
    let updated = sqlx::query(
        "UPDATE job_tasks SET status = $4, finished_at = now(), lease_until = NULL,
                progress = CASE WHEN $4 = 'succeeded' THEN 100 ELSE progress END
         WHERE id = $1 AND worker_id = $2 AND attempt = $3 AND status = 'running'",
    )
    .bind(task.id)
    .bind(worker_id)
    .bind(task.attempt)
    .bind(status)
    .execute(tx)
    .await?;
    Ok(updated.rows_affected() == 1)
}

/// Kemajuan dan laporan mutu. Diabaikan jika task sudah berpindah ke worker lain.
pub async fn set_progress(pool: &PgPool, task: &TaskRow, percent: u8) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE job_tasks SET progress = $3 WHERE id = $1 AND attempt = $2 AND status = 'running'",
    )
    .bind(task.id)
    .bind(task.attempt)
    .bind(i16::from(percent.min(99)))
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn set_report(pool: &PgPool, task: &TaskRow, report: &OcrReport) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE job_tasks SET report = $3 WHERE id = $1 AND attempt = $2 AND status = 'running'",
    )
    .bind(task.id)
    .bind(task.attempt)
    .bind(Json(report))
    .execute(pool)
    .await?;
    Ok(())
}

pub struct NewOutput<'a> {
    pub display_name: &'a str,
    pub internal_name: &'a str,
    pub relative_path: &'a str,
    pub mime_type: &'a str,
    pub size_bytes: i64,
    pub sort_order: i32,
    pub page_count: Option<i32>,
    pub role: &'static str,
}

/// Expiry selalu disalin dari job, tidak pernah dihitung ulang.
pub async fn insert_output(
    tx: &mut PgConnection,
    job_id: Uuid,
    output: NewOutput<'_>,
) -> Result<(), AppError> {
    sqlx::query(
        "INSERT INTO job_files (job_id, original_name, internal_name, relative_path, mime_type,
                                size_bytes, sort_order, page_count, file_role, status, expires_at)
         SELECT id, $2, $3, $4, $5, $6, $7, $8, $9, 'ready', expires_at
         FROM processing_jobs WHERE id = $1",
    )
    .bind(job_id)
    .bind(output.display_name)
    .bind(output.internal_name)
    .bind(output.relative_path)
    .bind(output.mime_type)
    .bind(output.size_bytes)
    .bind(output.sort_order)
    .bind(output.page_count)
    .bind(output.role)
    .execute(tx)
    .await?;
    Ok(())
}

pub async fn finish_job(
    tx: &mut PgConnection,
    job_id: Uuid,
    status: &'static str,
    error: Option<&AppError>,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE processing_jobs
         SET status = $2, outcome = $2, completed_at = now(), error_code = $3,
             error_message = $4, error_params = $5
         WHERE id = $1 AND status = 'processing'",
    )
    .bind(job_id)
    .bind(status)
    .bind(error.map(AppError::code))
    .bind(error.map(AppError::public_message))
    .bind(error.and_then(AppError::params).map(Json))
    .execute(tx)
    .await?;
    Ok(())
}

/// Task yang berulang kali kehilangan worker dianggap gagal, supaya job tidak menggantung.
pub async fn fail_exhausted(pool: &PgPool) -> Result<u64, AppError> {
    let failed = sqlx::query(
        "WITH dead AS (
             UPDATE job_tasks SET status = 'failed', finished_at = now(), lease_until = NULL
             WHERE status = 'running' AND lease_until <= now() AND attempt >= $1
             RETURNING job_id)
         UPDATE processing_jobs j
         SET status = 'failed', outcome = 'failed', completed_at = now(),
             error_code = 'PROCESSING_FAILED',
             error_message = 'Dokumen ini tidak berhasil diproses.'
         FROM dead WHERE j.id = dead.job_id AND j.status = 'processing'",
    )
    .bind(MAX_ATTEMPTS)
    .execute(pool)
    .await?;
    Ok(failed.rows_affected())
}
