//! Endpoint proses: validasi, antrean, dan status. Pengolahan nyata diuji di crate worker.

#![allow(clippy::unwrap_used)]

mod common;

use axum::{
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use common::{Client, PDF, PDF_MIME, TestApp, age_job};
use pdf_studio_core::{repositories::cleanup::heartbeat, workers::PROCESSING_WORKER};
use serde_json::{Value, json};
use sqlx::PgPool;

async fn job(app: &TestApp, tool: &str, files: usize) -> (Client, Vec<Value>) {
    let client = app.create_job(tool).await;
    let mut ids = Vec::new();
    for index in 0..files {
        let name = format!("{index}.pdf");
        let reply = app.upload(&client, &name, PDF_MIME, PDF).await;
        assert_eq!(reply.status, StatusCode::CREATED);
        ids.push(reply.json()["file"]["id"].clone());
    }
    (client, ids)
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_valid_request_is_queued_once(pool: PgPool) {
    let app = TestApp::new(pool.clone(), &[]).await;
    let (client, ids) = job(&app, "merge", 2).await;
    let options = json!({"tool": "merge", "file_ids": [ids[1], ids[0]]});
    let expiry = app.call(&client, Method::GET, "").await.json()["job"]["expires_at"].clone();

    let reply = app.process(&client, &options).await;
    assert_eq!(reply.status, StatusCode::ACCEPTED);
    assert_eq!(reply.json()["status"], "queued");
    assert_eq!(reply.json()["expires_at"], expiry);

    // Selama antre, proses kedua dan perubahan file ditolak.
    let again = app.process(&client, &options).await;
    again.assert_error(StatusCode::CONFLICT, "JOB_LOCKED");
    let upload = app.upload(&client, "c.pdf", PDF_MIME, PDF).await;
    upload.assert_error(StatusCode::CONFLICT, "JOB_LOCKED");
    let path = format!("/files/{}", ids[0].as_str().unwrap());
    let removal = app.call(&client, Method::DELETE, &path).await;
    removal.assert_error(StatusCode::CONFLICT, "JOB_LOCKED");

    let files = app.call(&client, Method::GET, "/files").await.json();
    assert_eq!(files["files"][0]["id"], ids[1], "urutan baru tersimpan");
    let tasks: i64 = sqlx::query_scalar("SELECT count(*) FROM job_tasks")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(tasks, 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn invalid_requests_are_rejected(pool: PgPool) {
    let app = TestApp::new(pool.clone(), &[]).await;
    let (client, ids) = job(&app, "merge", 2).await;
    let (other, foreign) = job(&app, "merge", 1).await;
    for (options, status, code) in [
        (
            json!({"tool": "merge"}),
            StatusCode::BAD_REQUEST,
            "INVALID_REQUEST",
        ),
        (
            json!({"tool": "hapus"}),
            StatusCode::BAD_REQUEST,
            "INVALID_REQUEST",
        ),
        (
            json!({"tool": "compress", "preset": "high"}),
            StatusCode::UNPROCESSABLE_ENTITY,
            "INVALID_OPTIONS",
        ),
        (
            json!({"tool": "merge", "file_ids": [ids[0]]}),
            StatusCode::UNPROCESSABLE_ENTITY,
            "NOT_ENOUGH_FILES",
        ),
        // File milik job lain tidak bisa diselipkan.
        (
            json!({"tool": "merge", "file_ids": [ids[0], foreign[0]]}),
            StatusCode::UNPROCESSABLE_ENTITY,
            "INVALID_OPTIONS",
        ),
    ] {
        app.process(&client, &options)
            .await
            .assert_error(status, code);
    }

    let empty = app.create_job("compress").await;
    let compress = json!({"tool": "compress", "preset": "high"});
    app.process(&empty, &compress)
        .await
        .assert_error(StatusCode::UNPROCESSABLE_ENTITY, "NOT_ENOUGH_FILES");

    let stranger = Client {
        id: client.id.clone(),
        token: other.token,
    };
    let options = json!({"tool": "merge", "file_ids": ids});
    app.process(&stranger, &options)
        .await
        .assert_error(StatusCode::NOT_FOUND, "NOT_FOUND");

    age_job(&pool, &client, 30).await;
    app.process(&client, &options)
        .await
        .assert_error(StatusCode::GONE, "JOB_EXPIRED");
}

#[sqlx::test(migrations = "../../migrations")]
async fn failures_are_visible_and_retryable(pool: PgPool) {
    let app = TestApp::new(pool.clone(), &[]).await;
    let (client, _) = job(&app, "compress", 1).await;
    let compress = json!({"tool": "compress", "preset": "high"});
    app.process(&client, &compress).await;
    for sql in [
        "UPDATE job_tasks SET status = 'failed'",
        "UPDATE processing_jobs SET status = 'failed', outcome = 'failed',
                error_code = 'CORRUPT_FILE', error_message = 'File rusak.',
                error_params = '{\"file\": 2}'",
    ] {
        sqlx::query(sql).execute(&pool).await.unwrap();
    }
    let shown = app.call(&client, Method::GET, "").await.json();
    assert_eq!(
        shown["job"]["error"],
        json!({"code": "CORRUPT_FILE", "message": "File rusak.", "params": {"file": 2}})
    );
    let retried = app.process(&client, &compress).await;
    assert_eq!(retried.status, StatusCode::ACCEPTED);
    assert_eq!(retried.json()["error"], Value::Null);
}

#[sqlx::test(migrations = "../../migrations")]
async fn processing_health_follows_the_worker(pool: PgPool) {
    let app = TestApp::new(pool.clone(), &[]).await;
    let down = app.get("/api/health/processing").await;
    assert_eq!(down.status, StatusCode::SERVICE_UNAVAILABLE);
    heartbeat(&pool, "w1", PROCESSING_WORKER, true)
        .await
        .unwrap();
    let up = app.get("/api/health/processing").await;
    assert_eq!(
        (up.status, up.json()),
        (StatusCode::OK, json!({"status": "up"}))
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn language_and_error_numbers_reach_the_other_side(pool: PgPool) {
    let app = TestApp::new(pool.clone(), &[]).await;
    let (client, ids) = job(&app, "merge", 2).await;
    let short = json!({"tool": "merge", "file_ids": [ids[0]]});
    let refused = app.process(&client, &short).await.json();
    assert_eq!(refused["error"]["params"], json!({"limit": 2}));

    let request = Request::post(format!("/api/jobs/{}/process", client.id))
        .header(header::AUTHORIZATION, format!("Bearer {}", client.token))
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::ACCEPT_LANGUAGE, "en-US,en;q=0.9")
        .body(Body::from(
            json!({"tool": "merge", "file_ids": ids}).to_string(),
        ))
        .unwrap();
    assert_eq!(app.send(request).await.status, StatusCode::ACCEPTED);
    let language: String = sqlx::query_scalar("SELECT language FROM job_tasks")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(language, "en");
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_queue_is_shared_fairly(pool: PgPool) {
    let app = TestApp::new(pool.clone(), &[("MAX_QUEUED_JOBS", "4")]).await;
    let light = json!({"tool": "compress", "preset": "light"});
    let mut clients = Vec::new();
    for _ in 0..4 {
        clients.push(job(&app, "compress", 1).await.0);
    }
    let sent = [0, 1, 2, 3].map(|index| app.process(&clients[index], &light));
    let [a, b, c, d] = sent;
    let (a, b, c, d) = tokio::join!(a, b, c, d);
    let replies = [a, b, c, d];
    let accepted = replies
        .iter()
        .filter(|reply| reply.status == StatusCode::ACCEPTED)
        .count();
    assert_eq!(accepted, 3);
    let index = replies
        .iter()
        .position(|reply| reply.status != StatusCode::ACCEPTED)
        .unwrap();
    replies[index].assert_error(StatusCode::TOO_MANY_REQUESTS, "TOO_MANY_ACTIVE");
    assert_eq!(replies[index].json()["error"]["params"]["limit"], 3);

    // Giliran kembali begitu salah satu dokumen selesai.
    sqlx::query(
        "UPDATE processing_jobs SET status = 'completed' WHERE id =
             (SELECT id FROM processing_jobs WHERE status = 'queued' LIMIT 1)",
    )
    .execute(&pool)
    .await
    .unwrap();
    let reply = app.process(&clients[index], &light).await;
    assert_eq!(reply.status, StatusCode::ACCEPTED);

    // Pengunjung lain tetap dibatasi panjang antrean seluruh server.
    let other = TestApp::new(pool, &[("MAX_QUEUED_JOBS", "3")]).await;
    let (client, _) = job(&other, "compress", 1).await;
    other
        .process(&client, &light)
        .await
        .assert_error(StatusCode::SERVICE_UNAVAILABLE, "SERVER_BUSY");
}
