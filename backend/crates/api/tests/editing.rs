//! Endpoint editor dan OCR: gambar tambahan, font, validasi, bahasa, dan kemajuan.

#![allow(clippy::unwrap_used)]

mod common;

use axum::http::{Method, StatusCode, header};
use common::{Client, PDF, PDF_MIME, TestApp, age_job};
use pdf_studio_core::{
    repositories::{cleanup::heartbeat, report_ocr_languages},
    workers::PROCESSING_WORKER,
};
use serde_json::{Value, json};
use sqlx::PgPool;

const PNG: &[u8] =
    b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\x01\0\0\0\x01\x08\x06\0\0\0\x1f\x15\xc4\x89\
\0\0\0\rIDATx\x9cc\xf8\xcf\xc0\xf0\x1f\0\x05\0\x01\xff\x89\x99=\x1d\0\0\0\0IEND\xaeB`\x82";

async fn editor(app: &TestApp) -> Client {
    with_document(app, "edit").await
}

async fn with_document(app: &TestApp, tool: &str) -> Client {
    let client = app.create_job(tool).await;
    let reply = app.upload(&client, "surat.pdf", PDF_MIME, PDF).await;
    assert_eq!(reply.status, StatusCode::CREATED);
    client
}

async fn picture(app: &TestApp, client: &Client) -> Value {
    let reply = app
        .upload_to(client, "images", "ttd.png", "image/png", PNG)
        .await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.json());
    reply.json()["file"]["id"].clone()
}

fn with_object(object: Value) -> Value {
    json!({"tool": "edit", "pages": [{"page": 1, "objects": [object]}]})
}

fn image(id: &Value) -> Value {
    with_object(json!({
        "type": "image", "x": 0, "y": 0, "width": 9, "height": 9, "file_id": id,
    }))
}

#[sqlx::test(migrations = "../../migrations")]
async fn editor_images_belong_to_their_job(pool: PgPool) {
    let app = TestApp::new(pool.clone(), &[]).await;
    let client = editor(&app).await;
    let id = picture(&app, &client).await;

    // Gambar editor bukan dokumen sumber, jadi tidak muncul di daftar file.
    let files = app.call(&client, Method::GET, "/files").await.json();
    assert_eq!(files["files"].as_array().unwrap().len(), 1);

    let other = editor(&app).await;
    app.process(&other, &image(&id))
        .await
        .assert_error(StatusCode::UNPROCESSABLE_ENTITY, "INVALID_OPTIONS");
    let stranger = Client {
        id: client.id.clone(),
        token: other.token.clone(),
    };
    app.upload_to(&stranger, "images", "a.png", "image/png", PNG)
        .await
        .assert_error(StatusCode::NOT_FOUND, "NOT_FOUND");
    let path = format!("/files/{}/download", id.as_str().unwrap());
    app.call(&other, Method::GET, &path)
        .await
        .assert_error(StatusCode::NOT_FOUND, "NOT_FOUND");

    // Dokumen dan alat lain ditolak di jalur ini.
    let wrong = app
        .upload_to(&client, "images", "a.pdf", PDF_MIME, PDF)
        .await;
    assert!(wrong.status.is_client_error());
    let merge = app.create_job("merge").await;
    app.upload_to(&merge, "images", "a.png", "image/png", PNG)
        .await
        .assert_error(StatusCode::NOT_FOUND, "NOT_FOUND");

    assert_eq!(
        app.process(&client, &image(&id)).await.status,
        StatusCode::ACCEPTED
    );
    // Isi editan disimpan di workspace yang ikut terhapus, bukan di basis data.
    let options: Value = sqlx::query_scalar("SELECT options FROM job_tasks")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(options, json!({"tool": "edit", "pages": []}));
    assert_eq!(app.stored_files(&client).len(), 3);
    let deadlines: i64 = sqlx::query_scalar(
        "SELECT count(DISTINCT expires_at) FROM job_files WHERE job_id = $1::uuid",
    )
    .bind(&client.id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(deadlines, 1, "semua file habis bersamaan");

    age_job(&pool, &other, 30).await;
    app.upload_to(&other, "images", "a.png", "image/png", PNG)
        .await
        .assert_error(StatusCode::GONE, "JOB_EXPIRED");
}

#[sqlx::test(migrations = "../../migrations")]
async fn only_tools_with_pictures_accept_them(pool: PgPool) {
    let app = TestApp::new(pool, &[]).await;
    let signer = with_document(&app, "sign").await;
    let id = picture(&app, &signer).await;
    let mut signed = image(&id);
    // Permintaan milik tool lain tidak boleh lewat walaupun isinya sama.
    app.process(&signer, &signed)
        .await
        .assert_error(StatusCode::UNPROCESSABLE_ENTITY, "INVALID_OPTIONS");
    signed["tool"] = json!("sign");
    assert_eq!(
        app.process(&signer, &signed).await.status,
        StatusCode::ACCEPTED
    );

    let marker = with_document(&app, "watermark").await;
    app.upload_to(&marker, "images", "a.png", "image/png", PNG)
        .await
        .assert_error(StatusCode::NOT_FOUND, "NOT_FOUND");
    signed["tool"] = json!("watermark");
    app.process(&marker, &signed)
        .await
        .assert_error(StatusCode::UNPROCESSABLE_ENTITY, "INVALID_OPTIONS");
}

#[sqlx::test(migrations = "../../migrations")]
async fn invalid_edits_are_rejected(pool: PgPool) {
    let app = TestApp::new(pool, &[]).await;
    let client = editor(&app).await;
    let rect = |change: fn(&mut Value)| {
        let mut object = json!({
            "type": "rect", "x": 0, "y": 0, "width": 5, "height": 5, "color": "#000000",
        });
        change(&mut object);
        with_object(object)
    };
    for (options, status, code) in [
        (
            rect(|object| object["color"] = json!("red")),
            StatusCode::BAD_REQUEST,
            "INVALID_REQUEST",
        ),
        (
            rect(|object| object["opacity"] = json!(3)),
            StatusCode::UNPROCESSABLE_ENTITY,
            "INVALID_OPTIONS",
        ),
        (
            rect(|object| object["x"] = json!(1e30)),
            StatusCode::UNPROCESSABLE_ENTITY,
            "INVALID_OPTIONS",
        ),
        (
            json!({"tool": "edit", "pages": []}),
            StatusCode::UNPROCESSABLE_ENTITY,
            "INVALID_OPTIONS",
        ),
        (
            json!({"tool": "edit", "pages": [{"page": 2}, {"page": 1}]}),
            StatusCode::UNPROCESSABLE_ENTITY,
            "INVALID_OPTIONS",
        ),
    ] {
        app.process(&client, &options)
            .await
            .assert_error(status, code);
    }
    // Halaman penuh teks melebihi batas badan permintaan biasa.
    let long = with_object(json!({
        "type": "text", "x": 0, "y": 0, "text": "a".repeat(150_000), "size": 9, "color": "#000000",
    }));
    let reply = app.process(&client, &long).await;
    assert_eq!(reply.status, StatusCode::ACCEPTED, "{}", reply.json());
}

#[sqlx::test(migrations = "../../migrations")]
async fn fonts_are_public_and_cacheable(pool: PgPool) {
    let app = TestApp::new(pool, &[]).await;
    let font = app.get("/api/fonts/serif-bold").await;
    assert_eq!(font.status, StatusCode::OK);
    assert_eq!(font.headers[header::CONTENT_TYPE], "font/ttf");
    assert_eq!(font.headers[header::CACHE_CONTROL], "public, max-age=86400");
    assert!(font.bytes.starts_with(&[0, 1, 0, 0]));
    app.get("/api/fonts/..%2Fsecret")
        .await
        .assert_error(StatusCode::NOT_FOUND, "NOT_FOUND");
}

#[sqlx::test(migrations = "../../migrations")]
async fn ocr_languages_progress_and_quality_are_shown(pool: PgPool) {
    let app = TestApp::new(pool.clone(), &[]).await;
    let languages = async || app.get("/api/tools").await.json()["limits"]["ocr_languages"].clone();
    assert_eq!(languages().await, json!([]));
    heartbeat(&pool, "w1", PROCESSING_WORKER, true)
        .await
        .unwrap();
    report_ocr_languages(&pool, "w1", &["eng".into(), "ind".into()])
        .await
        .unwrap();
    assert_eq!(languages().await, json!(["eng", "ind"]));

    let client = app.create_job("ocr").await;
    app.upload(&client, "scan.pdf", PDF_MIME, PDF).await;
    let strange = json!({"tool": "ocr", "languages": ["../eng"]});
    app.process(&client, &strange)
        .await
        .assert_error(StatusCode::UNPROCESSABLE_ENTITY, "INVALID_OPTIONS");
    let options = json!({"tool": "ocr", "languages": ["ind"]});
    assert_eq!(
        app.process(&client, &options).await.status,
        StatusCode::ACCEPTED
    );

    let set = async |job: &str, report: Value| {
        sqlx::query("UPDATE processing_jobs SET status = $1")
            .bind(job)
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query("UPDATE job_tasks SET progress = 40, report = $1")
            .bind(report)
            .execute(&pool)
            .await
            .unwrap();
        app.call(&client, Method::GET, "").await.json()["job"].clone()
    };
    let report = json!({"pages": 3, "confidence": 88, "low": [], "empty": [2], "kept": [],
                        "straightened": [3]});
    assert_eq!(set("processing", report.clone()).await["progress"], 40);
    let done = set("completed", report.clone()).await;
    assert_eq!(
        (&done["report"], &done["progress"]),
        (&report, &Value::Null)
    );
}
