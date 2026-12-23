use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use axum::{Json, extract::State};
use pdf_studio_core::services::reports::{self, PublicStats};
use tokio::sync::Mutex;

use crate::{AppState, errors::ApiError};

const FRESH_FOR: Duration = Duration::from_secs(30);

/// Halaman depan tidak boleh membebani database setiap kali dibuka.
pub type StatsCache = Arc<Mutex<Option<(Instant, PublicStats)>>>;

/// Pemakaian tujuh hari terakhir, tanpa data pengguna.
#[utoipa::path(get, path = "/api/stats", responses((status = 200, body = PublicStats)))]
pub async fn show(State(state): State<AppState>) -> Result<Json<PublicStats>, ApiError> {
    let mut cache = state.stats.lock().await;
    if let Some((at, stats)) = cache.as_ref()
        && at.elapsed() < FRESH_FOR
    {
        return Ok(Json(stats.clone()));
    }
    let stats = reports::public(&state.pool, &state.config).await?;
    *cache = Some((Instant::now(), stats.clone()));
    Ok(Json(stats))
}
