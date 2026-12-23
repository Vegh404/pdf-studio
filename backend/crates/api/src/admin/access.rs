use axum::{
    extract::FromRequestParts,
    http::{HeaderValue, request::Parts},
};
use pdf_studio_core::{
    config::AppEnv,
    errors::AppError,
    repositories::admin::Session,
    services::admin::{self, SESSION_HOURS},
};

use crate::{AppState, api::access::cookie_token, errors::ApiError};

const COOKIE_NAME: &str = "pdf_admin";

/// Handler yang memakai tipe ini pasti dipanggil oleh admin yang sudah masuk.
pub struct AdminAccess(pub Session);

impl FromRequestParts<AppState> for AdminAccess {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        let token = cookie_token(&parts.headers, COOKIE_NAME).ok_or(AppError::NotSignedIn)?;
        Ok(Self(admin::authorize(&state.pool, &token).await?))
    }
}

/// `Strict` mencegah situs lain mengirim perintah memakai sesi admin. Tanpa `token`, cookie dihapus.
pub fn session_cookie(state: &AppState, token: Option<&str>) -> Result<HeaderValue, AppError> {
    let secure = match state.config.env {
        AppEnv::Production => "; Secure",
        AppEnv::Development => "",
    };
    let max_age = token.map_or(0, |_| SESSION_HOURS * 3600);
    let value = token.unwrap_or_default();
    let mut header = HeaderValue::from_str(&format!(
        "{COOKIE_NAME}={value}; Path=/api/admin; Max-Age={max_age}; HttpOnly; SameSite=Strict{secure}"
    ))
    .map_err(|_| AppError::Internal("invalid cookie value".into()))?;
    header.set_sensitive(true);
    Ok(header)
}
