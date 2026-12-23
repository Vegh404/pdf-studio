//! Request ID, log request, CORS, header keamanan, dan penanganan panic.

use std::{any::Any, time::Instant};

use axum::{
    Router,
    extract::Request,
    http::{HeaderName, HeaderValue, Method, header},
    middleware::Next,
    response::{IntoResponse, Response},
};
use pdf_studio_core::{config::Config, errors::AppError};
use tower_http::{
    catch_panic::CatchPanicLayer,
    cors::{AllowOrigin, CorsLayer},
    set_header::SetResponseHeaderLayer,
};
use tracing::Instrument;
use uuid::Uuid;

use crate::errors::ApiError;

const REQUEST_ID_HEADER: HeaderName = HeaderName::from_static("x-request-id");

tokio::task_local! {
    static REQUEST_ID: Uuid;
}

pub fn current_request_id() -> String {
    REQUEST_ID.try_with(Uuid::to_string).unwrap_or_default()
}

pub fn cors(config: &Config) -> Result<CorsLayer, AppError> {
    let origins = config
        .cors_allowed_origins
        .iter()
        .map(|origin| HeaderValue::from_str(origin))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| AppError::Internal("invalid CORS origin".into()))?;
    Ok(CorsLayer::new()
        .allow_origin(AllowOrigin::list(origins))
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PATCH,
            Method::PUT,
            Method::DELETE,
        ])
        .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION])
        .expose_headers([REQUEST_ID_HEADER])
        .allow_credentials(true))
}

/// Layer terakhir berada paling luar, sehingga request ID tersedia bagi semua layer lain.
pub fn apply(router: Router, cors: CorsLayer) -> Router {
    let fixed_header = |name: HeaderName, value: &'static str| {
        SetResponseHeaderLayer::if_not_present(name, HeaderValue::from_static(value))
    };
    router
        .layer(CatchPanicLayer::custom(handle_panic))
        .layer(cors)
        .layer(fixed_header(header::X_CONTENT_TYPE_OPTIONS, "nosniff"))
        .layer(fixed_header(header::REFERRER_POLICY, "no-referrer"))
        .layer(fixed_header(header::CACHE_CONTROL, "no-store"))
        .layer(axum::middleware::from_fn(request_context))
}

/// ID selalu dibuat server; nilai dari klien diabaikan agar log tidak bisa disisipi.
async fn request_context(request: Request, next: Next) -> Response {
    let id = Uuid::new_v4();
    // Query string sengaja tidak dicatat karena bisa memuat data sensitif.
    let span = tracing::info_span!(
        "request",
        request_id = %id,
        method = %request.method(),
        path = request.uri().path(),
    );
    REQUEST_ID
        .scope(
            id,
            async move {
                let started = Instant::now();
                let mut response = next.run(request).await;
                if let Ok(value) = HeaderValue::from_str(&id.to_string()) {
                    response.headers_mut().insert(REQUEST_ID_HEADER, value);
                }
                tracing::info!(
                    status = response.status().as_u16(),
                    duration_ms = started.elapsed().as_millis() as u64,
                    "request completed"
                );
                response
            }
            .instrument(span),
        )
        .await
}

/// Isi panic tidak dicatat di sini karena bisa memuat data pengguna.
fn handle_panic(_: Box<dyn Any + Send + 'static>) -> Response {
    ApiError(AppError::Internal("handler panicked".into())).into_response()
}

#[cfg(test)]
mod tests {
    use axum::{body::Body, http::StatusCode, routing::get};
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    use super::*;

    #[tokio::test]
    async fn panic_becomes_a_safe_error_response() {
        async fn explode() -> StatusCode {
            panic!("rahasia-internal")
        }
        let app = apply(Router::new().route("/", get(explode)), CorsLayer::new());
        let response = app.oneshot(Request::new(Body::empty())).await.unwrap();
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
        let header = response.headers()[REQUEST_ID_HEADER]
            .to_str()
            .unwrap()
            .to_owned();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["error"]["code"], "INTERNAL_ERROR");
        assert_eq!(body["error"]["request_id"], header);
        assert!(!body.to_string().contains("rahasia-internal"));
    }
}
