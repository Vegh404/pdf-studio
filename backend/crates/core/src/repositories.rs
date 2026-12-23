//! Query database. Handler HTTP tidak menulis SQL sendiri.

pub mod cleanup;
pub mod jobs;
pub mod tasks;

use std::time::Duration;

use sqlx::PgPool;

use crate::errors::AppError;

pub async fn ping(pool: &PgPool) -> Result<(), AppError> {
    sqlx::query("SELECT 1").execute(pool).await?;
    Ok(())
}

/// Ada worker jenis ini yang baru saja melapor sehat.
pub async fn worker_alive(pool: &PgPool, kind: &str, within: Duration) -> Result<bool, AppError> {
    Ok(sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM worker_heartbeats
                        WHERE kind = $1 AND last_success_at > now() - make_interval(secs => $2))",
    )
    .bind(kind)
    .bind(within.as_secs_f64())
    .fetch_one(pool)
    .await?)
}
