//! Logika bisnis yang dipanggil handler dan worker.

pub mod admin;
pub mod jobs;
pub mod reports;

use std::time::Duration;

use sqlx::PgPool;

use crate::{errors::AppError, repositories};

const DATABASE_CHECK_TIMEOUT: Duration = Duration::from_secs(2);

/// Memastikan database benar-benar menjawab query dalam waktu singkat.
pub async fn check_database(pool: &PgPool) -> Result<(), AppError> {
    tokio::time::timeout(DATABASE_CHECK_TIMEOUT, repositories::ping(pool))
        .await
        .map_err(|_| AppError::Unavailable("database check timed out".into()))?
}
