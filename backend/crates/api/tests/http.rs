//! Uji API terhadap PostgreSQL sungguhan. Setiap test memakai database sementara sendiri.

#![allow(clippy::unwrap_used)]

mod common;

use axum::{
    body::Body,
    http::{Method, Request, StatusCode},
};
use common::{Reply, TestApp};
use serde_json::Value;
use sqlx::PgPool;

const ORIGIN: &str = "http://localhost:5173";

async fn send(app: &TestApp, method: Method, uri: &str, origin: &str) -> Reply {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header("origin", origin)
        .body(Body::empty());
    app.send(request.unwrap()).await
}

async fn get(app: &TestApp, uri: &str) -> Reply {
    send(app, Method::GET, uri, ORIGIN).await
}

#[sqlx::test(migrations = "../../migrations")]
async fn health_reports_live_database(pool: PgPool) {
    let app = TestApp::new(pool, &[]).await;
    let reply = get(&app, "/api/health").await;
    assert_eq!(
        (reply.status, &reply.json()["status"]),
        (StatusCode::OK, &Value::from("up"))
    );
    assert_eq!(reply.headers["x-content-type-options"], "nosniff");
    assert_eq!(reply.headers["cache-control"], "no-store");

    let reply = get(&app, "/api/health/ready").await;
    assert_eq!(
        (reply.status, &reply.json()["database"]),
        (StatusCode::OK, &Value::from("up"))
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn readiness_fails_when_database_is_gone(pool: PgPool) {
    let app = TestApp::new(pool.clone(), &[]).await;
    pool.close().await;
    let reply = get(&app, "/api/health/ready").await;
    assert_eq!(reply.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(reply.json()["database"], "down");
    assert_eq!(get(&app, "/api/health").await.status, StatusCode::OK);
}

#[sqlx::test(migrations = "../../migrations")]
async fn errors_share_one_shape(pool: PgPool) {
    let app = TestApp::new(pool, &[]).await;
    let reply = get(&app, "/api/tidak-ada").await;
    reply.assert_error(StatusCode::NOT_FOUND, "NOT_FOUND");
    assert_eq!(
        reply.json()["error"]["request_id"],
        reply.headers["x-request-id"].to_str().unwrap()
    );
    send(&app, Method::DELETE, "/api/health", ORIGIN)
        .await
        .assert_error(StatusCode::METHOD_NOT_ALLOWED, "METHOD_NOT_ALLOWED");
}

#[sqlx::test(migrations = "../../migrations")]
async fn cors_only_allows_configured_origin(pool: PgPool) {
    let app = TestApp::new(pool, &[]).await;
    let reply = get(&app, "/api/health").await;
    assert_eq!(reply.headers["access-control-allow-origin"], ORIGIN);
    let reply = send(&app, Method::GET, "/api/health", "https://evil.example").await;
    assert!(!reply.headers.contains_key("access-control-allow-origin"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn tools_and_openapi_are_served(pool: PgPool) {
    let app = TestApp::new(pool, &[]).await;
    let body = get(&app, "/api/tools").await.json();
    assert_eq!(body["limits"]["retention_minutes"], 30);
    // Hanya tool yang pemrosesnya nyata dan teruji yang boleh mengaku tersedia.
    let available: Vec<_> = body["tools"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|t| t["status"] == "available")
        .map(|t| t["id"].as_str().unwrap())
        .collect();
    assert_eq!(
        available,
        [
            "merge",
            "split",
            "organize",
            "compress",
            "docx-to-pdf",
            "xlsx-to-pdf",
            "pptx-to-pdf",
            "pdf-to-docx",
            "pdf-to-xlsx",
            "pdf-to-pptx",
            "image-to-pdf",
            "pdf-to-image",
            "edit",
            "sign",
            "watermark",
            "page-numbers",
            "ocr",
            "repair",
            "lock",
            "unlock"
        ]
    );
    let doc = get(&app, "/api/openapi.json").await.json();
    assert!(doc["paths"]["/api/jobs/{job_id}/download/{file_id}"].is_object());
}
