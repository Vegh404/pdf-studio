//! Endpoint publik.

mod health;
mod tools;

use axum::{Json, Router, routing::get};
use utoipa::OpenApi;

use crate::AppState;

#[derive(OpenApi)]
#[openapi(
    info(
        title = "PDF Studio API",
        description = "API pengolah dokumen PDF Studio."
    ),
    paths(health::live, health::ready, tools::list),
    components(schemas(crate::errors::ErrorResponse))
)]
struct ApiDoc;

async fn openapi() -> Json<utoipa::openapi::OpenApi> {
    Json(ApiDoc::openapi())
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/health", get(health::live))
        .route("/health/ready", get(health::ready))
        .route("/tools", get(tools::list))
        .route("/openapi.json", get(openapi))
}
