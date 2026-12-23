//! Pemeriksaan akses job. Handler yang memakai `JobAccess` pasti sudah terotorisasi.

use axum::{
    extract::{FromRequestParts, RawPathParams},
    http::{HeaderMap, header, request::Parts},
};
use pdf_studio_core::{auth::JobToken, errors::AppError, models::Job, services};
use tokio::time::Instant;
use uuid::Uuid;

use crate::{AppState, errors::ApiError};

pub const COOKIE_NAME: &str = "pdf_job";

pub struct JobAccess {
    pub job: Job,
    /// Saat akses berakhir menurut jam database, dinyatakan dalam jam monotonik proses ini.
    pub deadline: Instant,
    file_id: Option<Uuid>,
}

impl JobAccess {
    pub fn file_id(&self) -> Result<Uuid, AppError> {
        self.file_id.ok_or(AppError::NotFound)
    }
}

impl FromRequestParts<AppState> for JobAccess {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        let params = RawPathParams::from_request_parts(parts, state)
            .await
            .map_err(|_| AppError::NotFound)?;
        let id_of = |name: &str| {
            params
                .iter()
                .find(|(key, _)| *key == name)
                .and_then(|(_, v)| Uuid::parse_str(v).ok())
        };
        let job_id = id_of("job_id").ok_or(AppError::NotFound)?;
        let token = token_from(&parts.headers).ok_or(AppError::NotFound)?;
        // Diambil sebelum query, sehingga batas ini tidak pernah lebih lambat dari database.
        let started = Instant::now();
        let job = services::jobs::authorize(&state.pool, job_id, &token).await?;
        let remaining = (job.deadline - job.server_time)
            .to_std()
            .unwrap_or_default();
        Ok(Self {
            job,
            deadline: started + remaining,
            file_id: id_of("file_id"),
        })
    }
}

fn token_from(headers: &HeaderMap) -> Option<JobToken> {
    if let Some(value) = headers.get(header::AUTHORIZATION) {
        return JobToken::parse(value.to_str().ok()?.strip_prefix("Bearer ")?);
    }
    cookie_token(headers, COOKIE_NAME)
}

pub fn cookie_token(headers: &HeaderMap, wanted: &str) -> Option<JobToken> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(name, _)| *name == wanted)
        .and_then(|(_, value)| JobToken::parse(value))
}
