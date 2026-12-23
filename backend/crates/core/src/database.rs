//! Connection pool dan migration.

use sqlx::{PgPool, migrate::Migrator, postgres::PgPoolOptions};

use crate::{config::Config, errors::AppError};

pub static MIGRATOR: Migrator = sqlx::migrate!("../../migrations");

/// Membuat pool tanpa langsung terhubung, sehingga API tetap dapat melaporkan
/// kondisi database lewat health check ketika database mati.
pub fn create_pool(config: &Config) -> Result<PgPool, AppError> {
    PgPoolOptions::new()
        .max_connections(config.database_max_connections)
        .acquire_timeout(config.database_acquire_timeout)
        .connect_lazy(config.database_url.expose())
        .map_err(AppError::from)
}

pub async fn migrate(pool: &PgPool) -> Result<(), AppError> {
    MIGRATOR
        .run(pool)
        .await
        .map_err(|error| AppError::Internal(error.to_string()))
}
