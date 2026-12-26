//! Endpoint publik.

pub(crate) mod access;
mod chat;
mod fonts;
pub(crate) mod health;
mod jobs;
mod stats;
mod tools;

use axum::{
    Json, Router,
    extract::DefaultBodyLimit,
    routing::{delete, get, post},
};
use pdf_studio_core::config::Config;
use utoipa::OpenApi;

use crate::{AppState, admin};
pub use stats::StatsCache;

/// Ruang untuk header multipart di atas batas ukuran file.
const MULTIPART_OVERHEAD: u64 = 64 * 1024;
const JSON_BODY_LIMIT: usize = 16 * 1024;
/// Cukup untuk goresan tangan dan teks di setiap halaman dokumen besar.
const OPTIONS_BODY_LIMIT: usize = 3 * 1024 * 1024;

#[derive(OpenApi)]
#[openapi(
    info(
        title = "PDF Studio API",
        description = "API pengolah dokumen PDF Studio."
    ),
    paths(
        health::live,
        health::ready,
        health::cleanup,
        health::processing,
        tools::list,
        stats::show,
        fonts::show,
        chat::ask,
        jobs::create,
        jobs::show,
        jobs::cancel,
        jobs::list_files,
        jobs::upload,
        jobs::upload_image,
        jobs::remove_file,
        jobs::process,
        jobs::download
    ),
    components(schemas(crate::errors::ErrorResponse))
)]
struct ApiDoc;

async fn openapi() -> Json<utoipa::openapi::OpenApi> {
    let mut document = ApiDoc::openapi();
    document.merge(admin::AdminDoc::openapi());
    Json(document)
}

pub fn router(config: &Config) -> Router<AppState> {
    let upload_limit =
        DefaultBodyLimit::max((config.max_upload_bytes + MULTIPART_OVERHEAD) as usize);
    Router::new()
        .route("/health", get(health::live))
        .route("/health/ready", get(health::ready))
        .route("/health/cleanup", get(health::cleanup))
        .route("/health/processing", get(health::processing))
        .route("/tools", get(tools::list))
        .route("/stats", get(stats::show))
        .nest("/admin", admin::router())
        .route("/fonts/{id}", get(fonts::show))
        .route("/chat", post(chat::ask))
        .route("/openapi.json", get(openapi))
        .route("/jobs", post(jobs::create))
        .route("/jobs/{job_id}", get(jobs::show).delete(jobs::cancel))
        .route("/jobs/{job_id}/files/{file_id}", delete(jobs::remove_file))
        .route("/jobs/{job_id}/download/{file_id}", get(jobs::download))
        .layer(DefaultBodyLimit::max(JSON_BODY_LIMIT))
        .route(
            "/jobs/{job_id}/files",
            get(jobs::list_files).post(jobs::upload).layer(upload_limit),
        )
        .route(
            "/jobs/{job_id}/images",
            post(jobs::upload_image).layer(upload_limit),
        )
        .route(
            "/jobs/{job_id}/process",
            post(jobs::process).layer(DefaultBodyLimit::max(OPTIONS_BODY_LIMIT)),
        )
}
