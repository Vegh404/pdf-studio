use axum::{Json, extract::State, http::StatusCode};
use pdf_studio_core::{
    cleanup::worker::{self, CleanupHealth},
    repositories, services,
    workers::PROCESSING_WORKER,
};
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

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum CleanupStatus {
    Up,
    /// Worker berjalan, tetapi ada file yang terlambat dihapus.
    Degraded,
    Down,
}

#[derive(Serialize, ToSchema)]
pub struct Cleanup {
    pub status: CleanupStatus,
}

/// Kondisi penghapusan otomatis, untuk monitoring. Rincian jumlah hanya ada di log.
#[utoipa::path(
    get,
    path = "/api/health/cleanup",
    responses((status = 200, body = Cleanup), (status = 503, body = Cleanup))
)]
pub async fn cleanup(State(state): State<AppState>) -> (StatusCode, Json<Cleanup>) {
    let status = match worker::health(&state.pool, state.config.cleanup_interval).await {
        Ok(CleanupHealth::Up) => CleanupStatus::Up,
        Ok(CleanupHealth::Degraded) => CleanupStatus::Degraded,
        Ok(CleanupHealth::Down) => CleanupStatus::Down,
        Err(error) => {
            tracing::warn!(detail = %error, "cleanup health check failed");
            CleanupStatus::Down
        }
    };
    let code = match status {
        CleanupStatus::Up => StatusCode::OK,
        _ => StatusCode::SERVICE_UNAVAILABLE,
    };
    (code, Json(Cleanup { status }))
}

#[derive(Serialize, ToSchema)]
pub struct Processing {
    pub status: CheckStatus,
}

/// Ada worker yang siap memproses dokumen.
#[utoipa::path(
    get,
    path = "/api/health/processing",
    responses((status = 200, body = Processing), (status = 503, body = Processing))
)]
pub async fn processing(State(state): State<AppState>) -> (StatusCode, Json<Processing>) {
    let within = std::time::Duration::from_secs(60);
    match repositories::worker_alive(&state.pool, PROCESSING_WORKER, within).await {
        Ok(true) => (
            StatusCode::OK,
            Json(Processing {
                status: CheckStatus::Up,
            }),
        ),
        result => {
            if let Err(error) = result {
                tracing::warn!(detail = %error, "processing health check failed");
            }
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(Processing {
                    status: CheckStatus::Down,
                }),
            )
        }
    }
}
