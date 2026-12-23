//! Query database. Handler HTTP tidak menulis SQL sendiri.

pub mod admin;
pub mod cleanup;
pub mod jobs;
pub mod reports;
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

pub async fn report_ocr_languages(
    pool: &PgPool,
    worker_id: &str,
    languages: &[String],
) -> Result<(), AppError> {
    sqlx::query("UPDATE worker_heartbeats SET ocr_languages = $2 WHERE worker_id = $1")
        .bind(worker_id)
        .bind(languages)
        .execute(pool)
        .await?;
    Ok(())
}

/// Bahasa OCR dari worker yang sedang aktif. Kosong berarti OCR belum bisa dipakai.
pub async fn ocr_languages(pool: &PgPool, within: Duration) -> Result<Vec<String>, AppError> {
    let found: Option<Vec<String>> = sqlx::query_scalar(
        "SELECT ocr_languages FROM worker_heartbeats
         WHERE kind = $1 AND last_success_at > now() - make_interval(secs => $2)
         ORDER BY last_success_at DESC LIMIT 1",
    )
    .bind(crate::workers::PROCESSING_WORKER)
    .bind(within.as_secs_f64())
    .fetch_optional(pool)
    .await?;
    Ok(found.unwrap_or_default())
}
