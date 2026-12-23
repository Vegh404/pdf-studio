use axum::{
    extract::Path,
    http::header,
    response::{IntoResponse, Response},
};
use pdf_studio_core::{errors::AppError, fonts};

use crate::errors::{ApiError, ErrorResponse};

/// Font editor, persis seperti yang dipakai saat mengekspor.
#[utoipa::path(
    get,
    path = "/api/fonts/{id}",
    params(("id" = String, Path, example = "sans-bold")),
    responses(
        (status = 200, content_type = "font/ttf"),
        (status = 404, body = ErrorResponse)
    )
)]
pub async fn show(Path(id): Path<String>) -> Result<Response, ApiError> {
    let font = fonts::find(&id).ok_or(AppError::NotFound)?;
    Ok((
        [
            (header::CONTENT_TYPE, "font/ttf"),
            (header::CACHE_CONTROL, "public, max-age=86400"),
        ],
        font.data,
    )
        .into_response())
}
