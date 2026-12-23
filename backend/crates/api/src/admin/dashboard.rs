use std::time::Duration;

use axum::{
    Json,
    extract::{
        Query, State,
        rejection::{JsonRejection, QueryRejection},
    },
};
use chrono::{Days, NaiveDate};
use pdf_studio_core::{
    cleanup::{
        MAX_RETENTION_MINUTES, MIN_RETENTION_MINUTES,
        worker::{self, CleanupHealth},
    },
    errors::AppError,
    repositories::{
        self,
        admin::{self as admin_repo, Activity},
        reports::{self as reports_repo, CleanupProblem, ErrorGroup, JobFilter, JobRow, Now},
    },
    services::{
        admin::{self, Settings},
        reports::{self, Usage},
    },
    workers::PROCESSING_WORKER,
};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

use super::access::AdminAccess;
use crate::{
    AppState,
    api::health::{CheckStatus, CleanupStatus},
    errors::{ApiError, ErrorResponse},
};

const PAGE_SIZE: i64 = 25;
const MAX_PAGE: i64 = 10_000;
/// Catatan job disimpan selama ini, jadi rentang yang lebih panjang tidak akan lengkap.
const MAX_DAYS: u32 = 30;
const WORKER_SILENCE: Duration = Duration::from_secs(60);

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct Period {
    /// 1 sampai 30 hari terakhir. Default 7.
    days: Option<u32>,
}

impl Period {
    fn days(&self) -> Result<u32, AppError> {
        let days = self.days.unwrap_or(reports::PUBLIC_DAYS);
        (1..=MAX_DAYS)
            .contains(&days)
            .then_some(days)
            .ok_or(AppError::InvalidRequest)
    }
}

fn offset(page: Option<i64>) -> Result<i64, AppError> {
    let page = page.unwrap_or(1);
    (1..=MAX_PAGE)
        .contains(&page)
        .then_some((page - 1) * PAGE_SIZE)
        .ok_or(AppError::InvalidRequest)
}

#[derive(Serialize, ToSchema)]
pub struct Overview {
    usage: Usage,
    now: Now,
    /// Ukuran seluruh file sementara di disk.
    storage_bytes: u64,
    cleanup: CleanupStatus,
    /// Worker hanya menyala jika semua engine-nya ditemukan.
    processing: CheckStatus,
    ocr_languages: Vec<String>,
}

#[utoipa::path(get, path = "/api/admin/overview", params(Period), responses(
    (status = 200, body = Overview), (status = 401, body = ErrorResponse)
))]
pub async fn overview(
    State(state): State<AppState>,
    _: AdminAccess,
    period: Result<Query<Period>, QueryRejection>,
) -> Result<Json<Overview>, ApiError> {
    let Query(period) = period.map_err(|_| AppError::InvalidRequest)?;
    let pool = &state.pool;
    let processing = repositories::worker_alive(pool, PROCESSING_WORKER, WORKER_SILENCE).await?;
    Ok(Json(Overview {
        usage: reports::usage(pool, &state.config, period.days()?).await?,
        now: reports_repo::now(pool).await?,
        storage_bytes: state.storage.total_size().await?,
        cleanup: match worker::health(pool, state.config.cleanup_interval).await? {
            CleanupHealth::Up => CleanupStatus::Up,
            CleanupHealth::Degraded => CleanupStatus::Degraded,
            CleanupHealth::Down => CleanupStatus::Down,
        },
        processing: if processing {
            CheckStatus::Up
        } else {
            CheckStatus::Down
        },
        ocr_languages: repositories::ocr_languages(pool, WORKER_SILENCE).await?,
    }))
}

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct JobQuery {
    /// Status berjalan atau hasil akhir, misalnya `failed`.
    state: Option<String>,
    tool: Option<String>,
    /// Tanggal pertama, menurut zona waktu server.
    from: Option<NaiveDate>,
    /// Tanggal terakhir, ikut dihitung.
    to: Option<NaiveDate>,
    /// Mulai dari 1.
    page: Option<i64>,
}

#[derive(Serialize, ToSchema)]
pub struct JobPage {
    items: Vec<JobRow>,
    total: i64,
    page_size: i64,
}

/// Daftar job tanpa nama file atau isi dokumen.
#[utoipa::path(get, path = "/api/admin/jobs", params(JobQuery), responses(
    (status = 200, body = JobPage),
    (status = 400, body = ErrorResponse),
    (status = 401, body = ErrorResponse)
))]
pub async fn jobs(
    State(state): State<AppState>,
    _: AdminAccess,
    query: Result<Query<JobQuery>, QueryRejection>,
) -> Result<Json<JobPage>, ApiError> {
    let Query(query) = query.map_err(|_| AppError::InvalidRequest)?;
    let filter = JobFilter {
        state: query.state.as_deref(),
        tool: query.tool.as_deref(),
        from: query.from.map(|day| reports::start_of(day, &state.config)),
        until: query
            .to
            .and_then(|day| day.checked_add_days(Days::new(1)))
            .map(|day| reports::start_of(day, &state.config)),
    };
    let (items, total) =
        reports_repo::jobs(&state.pool, &filter, PAGE_SIZE, offset(query.page)?).await?;
    Ok(Json(JobPage {
        items,
        total,
        page_size: PAGE_SIZE,
    }))
}

#[derive(Serialize, ToSchema)]
pub struct Errors {
    processing: Vec<ErrorGroup>,
    cleanup: Vec<CleanupProblem>,
}

/// Proses yang gagal, dikelompokkan menurut kode, dan penghapusan file yang sedang bermasalah.
#[utoipa::path(get, path = "/api/admin/errors", params(Period), responses(
    (status = 200, body = Errors), (status = 401, body = ErrorResponse)
))]
pub async fn errors(
    State(state): State<AppState>,
    _: AdminAccess,
    period: Result<Query<Period>, QueryRejection>,
) -> Result<Json<Errors>, ApiError> {
    let Query(period) = period.map_err(|_| AppError::InvalidRequest)?;
    let since = reports::since(&state.config, period.days()?);
    Ok(Json(Errors {
        processing: reports_repo::errors(&state.pool, since).await?,
        cleanup: reports_repo::cleanup_problems(&state.pool).await?,
    }))
}

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct PageQuery {
    /// Mulai dari 1.
    page: Option<i64>,
}

#[derive(Serialize, ToSchema)]
pub struct ActivityPage {
    items: Vec<Activity>,
    total: i64,
    page_size: i64,
}

#[utoipa::path(get, path = "/api/admin/activity", params(PageQuery), responses(
    (status = 200, body = ActivityPage), (status = 401, body = ErrorResponse)
))]
pub async fn activity(
    State(state): State<AppState>,
    _: AdminAccess,
    query: Result<Query<PageQuery>, QueryRejection>,
) -> Result<Json<ActivityPage>, ApiError> {
    let Query(query) = query.map_err(|_| AppError::InvalidRequest)?;
    let (items, total) = admin_repo::activity(&state.pool, PAGE_SIZE, offset(query.page)?).await?;
    Ok(Json(ActivityPage {
        items,
        total,
        page_size: PAGE_SIZE,
    }))
}

#[derive(Serialize, ToSchema)]
pub struct SettingsView {
    max_upload_mb: u64,
    /// Batas atas dari konfigurasi server.
    max_upload_mb_limit: u64,
    retention_minutes: u32,
    retention_minutes_min: u32,
    retention_minutes_max: u32,
}

fn view(state: &AppState, settings: Settings) -> Json<SettingsView> {
    Json(SettingsView {
        max_upload_mb: settings.max_upload_mb(),
        max_upload_mb_limit: Settings::from_config(&state.config).max_upload_mb(),
        retention_minutes: settings.retention.minutes(),
        retention_minutes_min: MIN_RETENTION_MINUTES,
        retention_minutes_max: MAX_RETENTION_MINUTES,
    })
}

#[utoipa::path(get, path = "/api/admin/settings", responses(
    (status = 200, body = SettingsView), (status = 401, body = ErrorResponse)
))]
pub async fn settings(
    State(state): State<AppState>,
    _: AdminAccess,
) -> Result<Json<SettingsView>, ApiError> {
    let settings = admin::settings(&state.pool, &state.config).await?;
    Ok(view(&state, settings))
}

#[derive(Deserialize, ToSchema)]
pub struct UpdateSettings {
    max_upload_mb: u64,
    /// 5 sampai 30. Hanya berlaku untuk unggahan pertama setelah perubahan ini.
    retention_minutes: u32,
}

#[utoipa::path(put, path = "/api/admin/settings", request_body = UpdateSettings, responses(
    (status = 200, body = SettingsView),
    (status = 401, body = ErrorResponse),
    (status = 403, description = "Akun ini hanya boleh melihat", body = ErrorResponse),
    (status = 422, body = ErrorResponse)
))]
pub async fn update_settings(
    State(state): State<AppState>,
    AdminAccess(session): AdminAccess,
    body: Result<Json<UpdateSettings>, JsonRejection>,
) -> Result<Json<SettingsView>, ApiError> {
    let Json(body) = body.map_err(|_| AppError::InvalidRequest)?;
    let settings = admin::update_settings(
        &state.pool,
        &state.config,
        &session,
        body.max_upload_mb,
        body.retention_minutes,
    )
    .await?;
    Ok(view(&state, settings))
}
