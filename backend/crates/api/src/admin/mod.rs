//! Endpoint admin. Semuanya kecuali login memerlukan `AdminAccess`.

mod access;
mod dashboard;
mod session;

use axum::{
    Router,
    routing::{get, post},
};
use utoipa::OpenApi;

use crate::AppState;

#[derive(OpenApi)]
#[openapi(paths(
    session::login,
    session::logout,
    session::me,
    session::change_password,
    dashboard::overview,
    dashboard::jobs,
    dashboard::errors,
    dashboard::activity,
    dashboard::settings,
    dashboard::update_settings
))]
pub struct AdminDoc;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/login", post(session::login))
        .route("/logout", post(session::logout))
        .route("/me", get(session::me))
        .route("/password", post(session::change_password))
        .route("/overview", get(dashboard::overview))
        .route("/jobs", get(dashboard::jobs))
        .route("/errors", get(dashboard::errors))
        .route("/activity", get(dashboard::activity))
        .route(
            "/settings",
            get(dashboard::settings).put(dashboard::update_settings),
        )
}
