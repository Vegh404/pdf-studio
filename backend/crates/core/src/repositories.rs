//! Query database. Handler HTTP tidak menulis SQL sendiri.

pub mod cleanup;
pub mod jobs;
pub mod tasks;

use sqlx::PgPool;

use crate::errors::AppError;

pub async fn ping(pool: &PgPool) -> Result<(), AppError> {
    sqlx::query("SELECT 1").execute(pool).await?;
    Ok(())
}
