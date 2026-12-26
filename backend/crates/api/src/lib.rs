//! Lapisan HTTP PDF Studio.

pub mod admin;
pub mod api;
pub mod assistant;
pub mod errors;
pub mod limits;
pub mod middleware;

use std::sync::Arc;

use axum::Router;
use pdf_studio_core::{
    config::Config, errors::AppError, services::admin::LoginGuard, storage::JobStorage,
};
use sqlx::PgPool;
use tokio::sync::Semaphore;

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub config: Arc<Config>,
    pub storage: JobStorage,
    pub upload_slots: Arc<Semaphore>,
    pub logins: Arc<LoginGuard>,
    pub limiter: Arc<limits::Limiter>,
    pub stats: api::StatsCache,
    /// Kosong jika asisten tidak dinyalakan.
    pub assistant: Option<Arc<assistant::Assistant>>,
}

impl AppState {
    pub fn new(pool: PgPool, config: Config) -> Self {
        Self {
            pool,
            storage: JobStorage::new(config.storage_root.clone()),
            upload_slots: Arc::new(Semaphore::new(config.max_concurrent_uploads)),
            logins: Arc::default(),
            limiter: Arc::new(limits::Limiter::new(&config)),
            stats: api::StatsCache::default(),
            assistant: config
                .assistant
                .clone()
                .map(|config| Arc::new(assistant::Assistant::new(config))),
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
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            limits::guard,
        ))
        .with_state(state);
    Ok(middleware::apply(router, cors))
}
