use std::time::Duration;

use axum::{Json, extract::State};
use pdf_studio_core::{
    models::Tool,
    processing::{TOOLS, options::MAX_OUTPUT_FILES},
    repositories,
    services::admin::{self, Settings},
};
use serde::Serialize;
use utoipa::ToSchema;

use crate::AppState;

#[derive(Serialize, ToSchema)]
pub struct ToolList {
    pub tools: Vec<Tool>,
    pub limits: Limits,
    /// Pertanyaan kepada Lavi bisa dijawab AI lewat `/api/chat`.
    pub assistant: bool,
}

#[derive(Serialize, ToSchema)]
pub struct Limits {
    pub max_upload_bytes: u64,
    pub max_files_per_job: u32,
    pub max_job_bytes: u64,
    pub retention_minutes: u32,
    pub max_pages_per_job: u32,
    pub max_output_files: u32,
    pub ocr_max_pages: u32,
    /// Kode bahasa Tesseract yang terpasang. Kosong berarti OCR sedang tidak tersedia.
    pub ocr_languages: Vec<String>,
}

/// Worker yang diam selama ini dianggap mati.
const WORKER_SILENCE: Duration = Duration::from_secs(60);

/// Daftar tool beserta ketersediaannya dan batas yang berlaku.
#[utoipa::path(get, path = "/api/tools", responses((status = 200, body = ToolList)))]
pub async fn list(State(state): State<AppState>) -> Json<ToolList> {
    let ocr_languages = repositories::ocr_languages(&state.pool, WORKER_SILENCE)
        .await
        .unwrap_or_else(|error| {
            tracing::warn!(detail = %error, "OCR languages are unknown");
            Vec::new()
        });
    let settings = admin::settings(&state.pool, &state.config)
        .await
        .unwrap_or_else(|error| {
            tracing::warn!(detail = %error, "settings are unknown");
            Settings::from_config(&state.config)
        });
    Json(ToolList {
        tools: TOOLS.to_vec(),
        limits: Limits {
            max_upload_bytes: settings.max_upload_bytes,
            max_files_per_job: state.config.max_files_per_job,
            max_job_bytes: state.config.max_job_bytes,
            retention_minutes: settings.retention.minutes(),
            max_pages_per_job: state.config.max_pages_per_job,
            max_output_files: MAX_OUTPUT_FILES,
            ocr_max_pages: state.config.ocr_max_pages,
            ocr_languages,
        },
        assistant: state.assistant.is_some(),
    })
}
