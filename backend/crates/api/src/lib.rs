//! Lapisan HTTP PDF Studio.

pub mod admin;
pub mod api;
pub mod errors;
pub mod middleware;

use std::sync::Arc;

use axum::Router;
use pdf_studio_core::{config::Config, errors::AppError};
use sqlx::PgPool;

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub config: Arc<Config>,
}

pub fn build_router(state: AppState) -> Result<Router, AppError> {
    let cors = middleware::cors(&state.config)?;
    let router = Router::new()
        .nest("/api", api::router())
        .fallback(errors::not_found)
        .method_not_allowed_fallback(errors::method_not_allowed)
        .with_state(state);
    Ok(middleware::apply(router, cors))
}
