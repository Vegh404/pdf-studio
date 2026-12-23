use axum::{Json, extract::State};
use pdf_studio_core::{
    models::Tool,
    processing::{TOOLS, options::MAX_OUTPUT_FILES},
};
use serde::Serialize;
use utoipa::ToSchema;

use crate::AppState;

#[derive(Serialize, ToSchema)]
pub struct ToolList {
    pub tools: Vec<Tool>,
    pub limits: Limits,
}

#[derive(Serialize, ToSchema)]
pub struct Limits {
    pub max_upload_bytes: u64,
    pub max_files_per_job: u32,
    pub max_job_bytes: u64,
    pub retention_minutes: u32,
    pub max_pages_per_job: u32,
    pub max_output_files: u32,
}

/// Daftar tool beserta ketersediaannya dan batas yang berlaku.
#[utoipa::path(get, path = "/api/tools", responses((status = 200, body = ToolList)))]
pub async fn list(State(state): State<AppState>) -> Json<ToolList> {
    Json(ToolList {
        tools: TOOLS.to_vec(),
        limits: Limits {
            max_upload_bytes: state.config.max_upload_bytes,
            max_files_per_job: state.config.max_files_per_job,
            max_job_bytes: state.config.max_job_bytes,
            retention_minutes: state.config.retention.minutes(),
            max_pages_per_job: state.config.max_pages_per_job,
            max_output_files: MAX_OUTPUT_FILES,
        },
    })
}
