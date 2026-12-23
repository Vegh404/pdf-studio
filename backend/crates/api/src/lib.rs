//! Lapisan HTTP PDF Studio.

pub mod admin;
pub mod api;
pub mod errors;
pub mod middleware;

use std::sync::Arc;

use axum::Router;
use pdf_studio_core::{config::Config, errors::AppError, storage::JobStorage};
use sqlx::PgPool;
use tokio::sync::Semaphore;

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub config: Arc<Config>,
    pub storage: JobStorage,
    pub upload_slots: Arc<Semaphore>,
}

impl AppState {
    pub fn new(pool: PgPool, config: Config) -> Self {
        Self {
            pool,
            storage: JobStorage::new(config.storage_root.clone()),
            upload_slots: Arc::new(Semaphore::new(config.max_concurrent_uploads)),
            config: Arc::new(config),
        }
    }
}

pub fn build_router(state: AppState) -> Result<Router, AppError> {
    let cors = middleware::cors(&state.config)?;
    let router = Router::new()
        .nest("/api", api::router(&state.config))
        .fallback(errors::not_found)
        .method_not_allowed_fallback(errors::method_not_allowed)
        .with_state(state);
    Ok(middleware::apply(router, cors))
}
