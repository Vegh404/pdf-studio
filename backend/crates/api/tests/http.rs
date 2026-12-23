//! Uji API terhadap PostgreSQL sungguhan. Setiap test memakai database sementara sendiri.

#![allow(clippy::unwrap_used)]

use std::sync::Arc;

use axum::{
    Router,
    body::Body,
    http::{HeaderMap, Method, Request, StatusCode},
};
use http_body_util::BodyExt;
use pdf_studio_api::{AppState, build_router};
use pdf_studio_core::config::Config;
use serde_json::Value;
use sqlx::PgPool;
use tower::ServiceExt;

fn app(pool: PgPool) -> Router {
    let root = std::env::temp_dir()
        .join("pdf-studio-test")
        .display()
        .to_string();
    let config = Config::from_lookup(|key| match key {
        "APP_ENV" => Some("development".into()),
        "DATABASE_URL" => Some("postgres://unused".into()),
        "STORAGE_ROOT" => Some(root.clone()),
        "CORS_ALLOWED_ORIGINS" => Some("http://localhost:5173".into()),
        _ => None,
    })
    .unwrap();
    build_router(AppState {
        pool,
        config: Arc::new(config),
    })
    .unwrap()
}

async fn send(
    app: Router,
    method: Method,
    uri: &str,
    origin: &str,
) -> (StatusCode, HeaderMap, Value) {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header("origin", origin)
        .body(Body::empty())
        .unwrap();
    let response = app.oneshot(request).await.unwrap();
    let (parts, body) = response.into_parts();
    let bytes = body.collect().await.unwrap().to_bytes();
    (
        parts.status,
        parts.headers,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

async fn get(app: Router, uri: &str) -> (StatusCode, HeaderMap, Value) {
    send(app, Method::GET, uri, "http://localhost:5173").await
}

#[sqlx::test(migrations = "../../migrations")]
async fn health_reports_live_database(pool: PgPool) {
    let (status, headers, body) = get(app(pool.clone()), "/api/health").await;
    assert_eq!(
        (status, &body["status"]),
        (StatusCode::OK, &Value::from("up"))
    );
    assert_eq!(headers["x-content-type-options"], "nosniff");
    assert_eq!(headers["cache-control"], "no-store");

    let (status, _, body) = get(app(pool), "/api/health/ready").await;
    assert_eq!(
        (status, &body["database"]),
        (StatusCode::OK, &Value::from("up"))
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn readiness_fails_when_database_is_gone(pool: PgPool) {
    pool.close().await;
    let (status, _, body) = get(app(pool.clone()), "/api/health/ready").await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["database"], "down");
    let (status, _, _) = get(app(pool), "/api/health").await;
    assert_eq!(status, StatusCode::OK);
}

#[sqlx::test(migrations = "../../migrations")]
async fn errors_share_one_shape(pool: PgPool) {
    let (status, headers, body) = get(app(pool.clone()), "/api/tidak-ada").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"]["code"], "NOT_FOUND");
    assert_eq!(
        body["error"]["request_id"],
        headers["x-request-id"].to_str().unwrap()
    );

    let (status, _, body) = send(
        app(pool),
        Method::DELETE,
        "/api/health",
        "http://localhost:5173",
    )
    .await;
    assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
    assert_eq!(body["error"]["code"], "METHOD_NOT_ALLOWED");
}

#[sqlx::test(migrations = "../../migrations")]
async fn cors_only_allows_configured_origin(pool: PgPool) {
    let (_, headers, _) = get(app(pool.clone()), "/api/health").await;
    assert_eq!(
        headers["access-control-allow-origin"],
        "http://localhost:5173"
    );
    let (_, headers, _) = send(
        app(pool),
        Method::GET,
        "/api/health",
        "https://evil.example",
    )
    .await;
    assert!(!headers.contains_key("access-control-allow-origin"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn tools_and_openapi_are_served(pool: PgPool) {
    let (status, _, body) = get(app(pool.clone()), "/api/tools").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["limits"]["retention_minutes"], 30);
    // Belum ada pemroses, jadi tidak boleh ada tool yang mengaku tersedia.
    assert!(
        body["tools"]
            .as_array()
            .unwrap()
            .iter()
            .all(|t| t["status"] == "coming_soon")
    );

    let (_, _, doc) = get(app(pool), "/api/openapi.json").await;
    assert!(doc["paths"]["/api/health/ready"].is_object());
}
