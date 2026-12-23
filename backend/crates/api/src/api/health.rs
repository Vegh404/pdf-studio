use axum::{Json, extract::State, http::StatusCode};
use pdf_studio_core::services;
use serde::Serialize;
use utoipa::ToSchema;

use crate::AppState;

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum CheckStatus {
    Up,
    Down,
}

#[derive(Serialize, ToSchema)]
pub struct Live {
    pub status: CheckStatus,
    pub version: &'static str,
}

#[derive(Serialize, ToSchema)]
pub struct Ready {
    pub status: CheckStatus,
    pub database: CheckStatus,
}

/// Proses API hidup. Tidak memeriksa dependency.
#[utoipa::path(get, path = "/api/health", responses((status = 200, body = Live)))]
pub async fn live() -> Json<Live> {
    Json(Live {
        status: CheckStatus::Up,
        version: env!("CARGO_PKG_VERSION"),
    })
}

/// API siap melayani request, termasuk koneksi database.
#[utoipa::path(
    get,
    path = "/api/health/ready",
    responses((status = 200, body = Ready), (status = 503, body = Ready))
)]
pub async fn ready(State(state): State<AppState>) -> (StatusCode, Json<Ready>) {
    match services::check_database(&state.pool).await {
        Ok(()) => (
            StatusCode::OK,
            Json(Ready {
                status: CheckStatus::Up,
                database: CheckStatus::Up,
            }),
        ),
        Err(error) => {
            tracing::warn!(detail = %error, "database check failed");
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(Ready {
                    status: CheckStatus::Down,
                    database: CheckStatus::Down,
                }),
            )
        }
    }
}
