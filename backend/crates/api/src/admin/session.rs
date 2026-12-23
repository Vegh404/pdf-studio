use axum::{
    Json,
    extract::{State, rejection::JsonRejection},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use chrono::{DateTime, Utc};
use pdf_studio_core::{
    auth::Secret, errors::AppError, repositories::admin::AdminRole, services::admin,
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::access::{AdminAccess, session_cookie};
use crate::{
    AppState,
    errors::{ApiError, ErrorResponse},
    limits::{Action, Client},
};

#[derive(Deserialize, ToSchema)]
pub struct Login {
    username: String,
    password: String,
}

#[derive(Deserialize, ToSchema)]
pub struct ChangePassword {
    current: String,
    /// Paling sedikit 12 karakter.
    new: String,
}

#[derive(Serialize, ToSchema)]
pub struct Me {
    username: String,
    role: AdminRole,
    expires_at: DateTime<Utc>,
}

/// Masuk sebagai admin. Sesi disimpan di cookie HttpOnly selama 8 jam.
#[utoipa::path(post, path = "/api/admin/login", request_body = Login, responses(
    (status = 204),
    (status = 401, body = ErrorResponse),
    (status = 429, description = "Terlalu banyak percobaan", body = ErrorResponse)
))]
pub async fn login(
    State(state): State<AppState>,
    client: Client,
    body: Result<Json<Login>, JsonRejection>,
) -> Result<Response, ApiError> {
    state.limiter.take(Action::Login, client)?;
    let Json(body) = body.map_err(|_| AppError::InvalidRequest)?;
    let password = Secret::new(body.password);
    let token = admin::login(
        &state.pool,
        &state.logins,
        client.0,
        &body.username,
        password,
    )
    .await?;
    let cookie = session_cookie(&state, Some(token.expose()))?;
    Ok((StatusCode::NO_CONTENT, [(header::SET_COOKIE, cookie)]).into_response())
}

#[utoipa::path(post, path = "/api/admin/logout", responses(
    (status = 204), (status = 401, body = ErrorResponse)
))]
pub async fn logout(
    State(state): State<AppState>,
    AdminAccess(session): AdminAccess,
) -> Result<Response, ApiError> {
    admin::logout(&state.pool, &session).await?;
    let cookie = session_cookie(&state, None)?;
    Ok((StatusCode::NO_CONTENT, [(header::SET_COOKIE, cookie)]).into_response())
}

#[utoipa::path(get, path = "/api/admin/me", responses(
    (status = 200, body = Me), (status = 401, body = ErrorResponse)
))]
pub async fn me(AdminAccess(session): AdminAccess) -> Json<Me> {
    Json(Me {
        username: session.username,
        role: session.role,
        expires_at: session.expires_at,
    })
}

/// Mengganti password sendiri. Sesi di perangkat lain ditutup.
#[utoipa::path(post, path = "/api/admin/password", request_body = ChangePassword, responses(
    (status = 204),
    (status = 401, body = ErrorResponse),
    (status = 422, body = ErrorResponse),
    (status = 429, body = ErrorResponse)
))]
pub async fn change_password(
    State(state): State<AppState>,
    AdminAccess(session): AdminAccess,
    client: Client,
    body: Result<Json<ChangePassword>, JsonRejection>,
) -> Result<StatusCode, ApiError> {
    let Json(body) = body.map_err(|_| AppError::InvalidRequest)?;
    let (current, new) = (Secret::new(body.current), Secret::new(body.new));
    admin::change_password(&state.pool, &state.logins, client.0, &session, current, new).await?;
    Ok(StatusCode::NO_CONTENT)
}
