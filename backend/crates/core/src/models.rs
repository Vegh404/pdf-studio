//! Tipe domain yang dipakai lintas modul.

use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::{FromRow, types::Json};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{errors::ErrorParams, formats::FileFormat, language::Text};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ToolCategory {
    Convert,
    Organize,
    Optimize,
    Edit,
    Ocr,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ToolStatus {
    Available,
    /// Unggahan sudah berfungsi, pemrosesnya belum.
    UploadOnly,
    ComingSoon,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Tool {
    pub id: &'static str,
    pub name: Text,
    pub description: Text,
    pub category: ToolCategory,
    pub status: ToolStatus,
    pub accepts: &'static [FileFormat],
    pub multiple: bool,
}

#[derive(Debug, Clone, FromRow)]
pub struct Job {
    pub id: Uuid,
    pub tool_type: String,
    pub status: String,
    pub error_code: Option<String>,
    pub error_message: Option<String>,
    pub error_params: Option<Json<ErrorParams>>,
    pub created_at: DateTime<Utc>,
    /// Kosong sampai upload pertama diterima.
    pub expires_at: Option<DateTime<Utc>>,
    /// Batas akses: `expires_at`, atau batas job tanpa upload.
    pub deadline: DateTime<Utc>,
    /// Jam database, satu-satunya acuan waktu untuk expiry.
    pub server_time: DateTime<Utc>,
}

impl Job {
    /// Input tidak boleh berubah selama dokumen antre atau diproses.
    pub fn accepts_changes(&self) -> bool {
        matches!(
            self.status.as_str(),
            "created" | "uploading" | "completed" | "failed"
        )
    }
}

#[derive(Debug, Clone, FromRow, Serialize, ToSchema)]
pub struct JobFile {
    pub id: Uuid,
    #[serde(rename = "name")]
    pub original_name: String,
    #[serde(skip)]
    pub relative_path: String,
    pub mime_type: String,
    pub size_bytes: i64,
    /// Diisi setelah dokumen diperiksa worker.
    pub page_count: Option<i32>,
    #[serde(rename = "role")]
    pub file_role: String,
    pub created_at: DateTime<Utc>,
}
