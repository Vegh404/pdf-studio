//! Ringkasan pemakaian. Tidak pernah membaca nama file, token, atau pilihan pengguna.

use chrono::{DateTime, NaiveDate, Utc};
use serde::Serialize;
use sqlx::{FromRow, PgPool};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::errors::AppError;

/// Hitungan satu tool dalam satu hari. Job yang sudah dibersihkan dihitung menurut hasil akhirnya.
#[derive(Debug, FromRow)]
pub struct UsageRow {
    pub day: NaiveDate,
    pub tool_type: String,
    pub jobs: i64,
    pub completed: i64,
    pub failed: i64,
    pub cancelled: i64,
    /// Habis waktunya sebelum selesai diproses.
    pub expired: i64,
    /// File asli milik job yang berhasil.
    pub files: i64,
}

pub async fn usage(
    pool: &PgPool,
    since: DateTime<Utc>,
    utc_offset_hours: i32,
) -> Result<Vec<UsageRow>, AppError> {
    Ok(sqlx::query_as(
        "SELECT (j.created_at AT TIME ZONE 'UTC' + make_interval(hours => $2))::date AS day,
                j.tool_type,
                count(*) AS jobs,
                count(*) FILTER (WHERE j.outcome = 'completed') AS completed,
                count(*) FILTER (WHERE j.outcome = 'failed') AS failed,
                count(*) FILTER (WHERE j.outcome = 'cancelled') AS cancelled,
                count(*) FILTER (WHERE j.outcome = 'expired') AS expired,
                COALESCE(sum(COALESCE((j.metadata->>'input_files')::bigint, f.files))
                         FILTER (WHERE j.outcome = 'completed'), 0)::bigint AS files
         FROM processing_jobs j
         LEFT JOIN LATERAL (SELECT count(*) AS files FROM job_files
                            WHERE job_id = j.id AND file_role = 'input') f ON true
         WHERE j.created_at >= $1
         GROUP BY 1, 2",
    )
    .bind(since)
    .bind(utc_offset_hours)
    .fetch_all(pool)
    .await?)
}

#[derive(Debug, FromRow, Serialize, ToSchema)]
pub struct Now {
    pub queued: i64,
    pub processing: i64,
    /// Job yang filenya masih tersimpan.
    pub stored: i64,
    /// Job yang penghapusannya pernah gagal dan sedang diulang.
    pub cleanup_retrying: i64,
    pub database_bytes: i64,
    pub database_version: String,
}

pub async fn now(pool: &PgPool) -> Result<Now, AppError> {
    Ok(sqlx::query_as(
        "SELECT count(*) FILTER (WHERE status = 'queued') AS queued,
                count(*) FILTER (WHERE status = 'processing') AS processing,
                count(*) AS stored,
                count(*) FILTER (WHERE cleanup_status = 'retry') AS cleanup_retrying,
                pg_database_size(current_database()) AS database_bytes,
                split_part(current_setting('server_version'), ' ', 1) AS database_version
         FROM processing_jobs WHERE status <> 'cleaned'",
    )
    .fetch_one(pool)
    .await?)
}

#[derive(Debug, FromRow, Serialize, ToSchema)]
pub struct JobRow {
    pub id: Uuid,
    pub tool: String,
    /// Status berjalan, atau hasil akhir jika job sudah ditutup.
    #[schema(example = "completed")]
    pub state: String,
    pub created_at: DateTime<Utc>,
    pub expires_at: Option<DateTime<Utc>>,
    pub duration_ms: Option<i64>,
    pub files: i64,
    pub bytes: i64,
    pub error_code: Option<String>,
    /// Kosong selama file masih tersimpan.
    pub cleaned_at: Option<DateTime<Utc>>,
    pub cleanup_attempts: i32,
}

#[derive(Debug, Default)]
pub struct JobFilter<'a> {
    pub state: Option<&'a str>,
    pub tool: Option<&'a str>,
    pub from: Option<DateTime<Utc>>,
    /// Tidak termasuk waktu ini.
    pub until: Option<DateTime<Utc>>,
}

pub async fn jobs(
    pool: &PgPool,
    filter: &JobFilter<'_>,
    limit: i64,
    offset: i64,
) -> Result<(Vec<JobRow>, i64), AppError> {
    let items = sqlx::query_as(
        "SELECT j.id, j.tool_type AS tool, j.state, j.created_at, j.expires_at,
                (extract(epoch FROM j.completed_at - j.started_at) * 1000)::bigint AS duration_ms,
                COALESCE((j.metadata->>'input_files')::bigint, f.files) AS files,
                COALESCE((j.metadata->>'input_bytes')::bigint, f.bytes) AS bytes,
                j.error_code, j.cleaned_at, j.cleanup_attempts
         FROM (SELECT *, CASE WHEN status IN ('expired', 'cancelled', 'cleaning', 'cleaned')
                              THEN COALESCE(outcome, 'expired') ELSE status END AS state
               FROM processing_jobs) j
         LEFT JOIN LATERAL (SELECT count(*) AS files, COALESCE(sum(size_bytes), 0)::bigint AS bytes
                            FROM job_files WHERE job_id = j.id AND file_role = 'input') f ON true
         WHERE ($1::text IS NULL OR j.state = $1) AND ($2::text IS NULL OR j.tool_type = $2)
           AND ($3::timestamptz IS NULL OR j.created_at >= $3)
           AND ($4::timestamptz IS NULL OR j.created_at < $4)
         ORDER BY j.created_at DESC, j.id LIMIT $5 OFFSET $6",
    )
    .bind(filter.state)
    .bind(filter.tool)
    .bind(filter.from)
    .bind(filter.until)
    .bind(limit)
    .bind(offset)
    .fetch_all(pool)
    .await?;
    let total = sqlx::query_scalar(
        "SELECT count(*)
         FROM (SELECT tool_type, created_at,
                      CASE WHEN status IN ('expired', 'cancelled', 'cleaning', 'cleaned')
                           THEN COALESCE(outcome, 'expired') ELSE status END AS state
               FROM processing_jobs) j
         WHERE ($1::text IS NULL OR j.state = $1) AND ($2::text IS NULL OR j.tool_type = $2)
           AND ($3::timestamptz IS NULL OR j.created_at >= $3)
           AND ($4::timestamptz IS NULL OR j.created_at < $4)",
    )
    .bind(filter.state)
    .bind(filter.tool)
    .bind(filter.from)
    .bind(filter.until)
    .fetch_one(pool)
    .await?;
    Ok((items, total))
}

#[derive(Debug, FromRow, Serialize, ToSchema)]
pub struct ErrorGroup {
    #[schema(example = "PASSWORD_PROTECTED")]
    pub code: String,
    pub tool: String,
    pub count: i64,
    pub last_at: DateTime<Utc>,
}

pub async fn errors(pool: &PgPool, since: DateTime<Utc>) -> Result<Vec<ErrorGroup>, AppError> {
    Ok(sqlx::query_as(
        "SELECT error_code AS code, tool_type AS tool, count(*) AS count,
                max(COALESCE(completed_at, created_at)) AS last_at
         FROM processing_jobs
         WHERE outcome = 'failed' AND error_code IS NOT NULL AND created_at >= $1
         GROUP BY 1, 2 ORDER BY count DESC, last_at DESC LIMIT 100",
    )
    .bind(since)
    .fetch_all(pool)
    .await?)
}

#[derive(Debug, FromRow, Serialize, ToSchema)]
pub struct CleanupProblem {
    pub job_id: Uuid,
    pub attempts: i32,
    /// Keterangan teknis tanpa path, nama file, atau isi dokumen.
    pub detail: Option<String>,
    pub next_attempt_at: Option<DateTime<Utc>>,
}

pub async fn cleanup_problems(pool: &PgPool) -> Result<Vec<CleanupProblem>, AppError> {
    Ok(sqlx::query_as(
        "SELECT id AS job_id, cleanup_attempts AS attempts, cleanup_last_error AS detail,
                cleanup_next_attempt_at AS next_attempt_at
         FROM processing_jobs WHERE status <> 'cleaned' AND cleanup_last_error IS NOT NULL
         ORDER BY cleanup_attempts DESC, created_at LIMIT 50",
    )
    .fetch_all(pool)
    .await?)
}
