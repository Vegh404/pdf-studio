//! Alur job, upload, dan download terhadap PostgreSQL dan filesystem sungguhan.

#![allow(clippy::unwrap_used)]

mod common;

use std::io::Write;

use axum::{
    body::{Body, Bytes},
    http::{Method, Request, StatusCode, header},
};
use common::{Client, PDF, PDF_MIME, TestApp, age_job};
use futures_util::{StreamExt, stream};
use pdf_studio_api::{AppState, build_router};
use serde_json::json;
use sqlx::PgPool;

fn ooxml(part: &str) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let options =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for name in ["[Content_Types].xml", part] {
        zip.start_file(name, options).unwrap();
        zip.write_all(b"<x/>").unwrap();
    }
    zip.finish().unwrap().into_inner()
}

#[sqlx::test(migrations = "../../migrations")]
async fn uploaded_file_can_be_listed_and_downloaded(pool: PgPool) {
    let app = TestApp::new(pool.clone(), &[]).await;
    let client = app.create_job("merge").await;

    let reply = app
        .upload(&client, "../../Laporan é.pdf", PDF_MIME, PDF)
        .await;
    assert_eq!(reply.status, StatusCode::CREATED);
    let body = reply.json();
    assert_eq!(body["file"]["name"], "Laporan é.pdf");
    assert_eq!(body["job"]["status"], "uploading");
    assert!(body["file"].get("relative_path").is_none());

    let files = app.stored_files(&client);
    assert_eq!(files.len(), 1);
    assert!(!files[0].display().to_string().contains("Laporan"));

    let detail = app.call(&client, Method::GET, "").await.json();
    assert_eq!(detail["files"].as_array().unwrap().len(), 1);
    let list = app.call(&client, Method::GET, "/files").await.json();
    assert_eq!(list["files"], detail["files"]);

    let id = body["file"]["id"].as_str().unwrap();
    let download = app
        .call(&client, Method::GET, &format!("/download/{id}"))
        .await;
    assert_eq!(
        (download.status, &download.bytes[..]),
        (StatusCode::OK, PDF)
    );
    assert_eq!(download.headers[header::CONTENT_TYPE], PDF_MIME);
    assert_eq!(
        download.headers[header::CONTENT_DISPOSITION],
        "attachment; filename=\"Laporan _.pdf\"; filename*=UTF-8''Laporan%20%C3%A9.pdf"
    );

    // Token hanya tersimpan sebagai hash.
    let stored: Vec<u8> = sqlx::query_scalar("SELECT access_token_hash FROM processing_jobs")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_ne!(stored, client.token.as_bytes());
    assert_eq!(stored.len(), 32);
}

#[sqlx::test(migrations = "../../migrations")]
async fn cookie_is_scoped_and_protected(pool: PgPool) {
    let app = TestApp::new(
        pool,
        &[
            ("APP_ENV", "production"),
            ("CORS_ALLOWED_ORIGINS", "https://pdf.example"),
        ],
    )
    .await;
    let request = Request::post("/api/jobs")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(r#"{"tool":"split"}"#))
        .unwrap();
    let reply = app.send(request).await;
    let cookie = reply.headers[header::SET_COOKIE].to_str().unwrap();
    let id = reply.json()["id"].as_str().unwrap().to_owned();
    for part in [
        "HttpOnly",
        "SameSite=Strict",
        "Secure",
        &format!("Path=/api/jobs/{id};"),
    ] {
        assert!(cookie.contains(part), "{part}");
    }
    let token = cookie.split(['=', ';']).nth(1).unwrap();
    assert!(!String::from_utf8_lossy(&reply.bytes).contains(token));
}

#[sqlx::test(migrations = "../../migrations")]
async fn unknown_tools_and_malformed_requests_are_rejected(pool: PgPool) {
    let app = TestApp::new(pool, &[]).await;
    let post = |body: &'static str| {
        Request::post("/api/jobs")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body))
            .unwrap()
    };
    app.send(post(r#"{"tool":"../x"}"#))
        .await
        .assert_error(StatusCode::NOT_FOUND, "NOT_FOUND");
    app.send(post("{"))
        .await
        .assert_error(StatusCode::BAD_REQUEST, "INVALID_REQUEST");
    assert_eq!(app.workspaces(), 0);

    let client = app.create_job("merge").await;
    let two = "--batas\r\nContent-Disposition: form-data; name=\"file\"; filename=\"a.pdf\"\r\n\r\n\
               %PDF-\r\n--batas\r\nContent-Disposition: form-data; name=\"file\"; filename=\"b.pdf\"\
               \r\n\r\n%PDF-\r\n--batas--\r\n";
    for body in ["bukan multipart", two] {
        let reply = app.upload_raw(&client, Body::from(body)).await;
        reply.assert_error(StatusCode::BAD_REQUEST, "INVALID_REQUEST");
    }
    assert!(app.stored_files(&client).is_empty());
}

#[sqlx::test(migrations = "../../migrations")]
async fn wrong_token_looks_like_a_missing_job(pool: PgPool) {
    let app = TestApp::new(pool, &[]).await;
    let owner = app.create_job("merge").await;
    let file = app.upload(&owner, "a.pdf", PDF_MIME, PDF).await.json();
    let file_path = format!("/download/{}", file["file"]["id"].as_str().unwrap());

    for token in ["0".repeat(64), String::new(), "x".repeat(64)] {
        let stranger = Client {
            id: owner.id.clone(),
            token,
        };
        for (method, path) in [
            (Method::GET, ""),
            (Method::GET, "/files"),
            (Method::GET, file_path.as_str()),
            (Method::DELETE, ""),
        ] {
            let reply = app.call(&stranger, method, path).await;
            reply.assert_error(StatusCode::NOT_FOUND, "NOT_FOUND");
        }
        let reply = app.upload(&stranger, "a.pdf", PDF_MIME, PDF).await;
        reply.assert_error(StatusCode::NOT_FOUND, "NOT_FOUND");
    }
    assert_eq!(app.stored_files(&owner).len(), 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn files_of_another_job_are_unreachable(pool: PgPool) {
    let app = TestApp::new(pool, &[]).await;
    let owner = app.create_job("merge").await;
    let other = app.create_job("merge").await;
    let file = app.upload(&owner, "a.pdf", PDF_MIME, PDF).await.json();
    let id = file["file"]["id"].as_str().unwrap();

    let reply = app
        .call(&other, Method::GET, &format!("/download/{id}"))
        .await;
    reply.assert_error(StatusCode::NOT_FOUND, "NOT_FOUND");
    let reply = app
        .call(&other, Method::DELETE, &format!("/files/{id}"))
        .await;
    reply.assert_error(StatusCode::NOT_FOUND, "NOT_FOUND");
    assert_eq!(app.stored_files(&owner).len(), 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn invalid_files_are_rejected_and_removed(pool: PgPool) {
    let app = TestApp::new(pool, &[]).await;
    let client = app.create_job("merge").await;
    let mismatch = (StatusCode::UNSUPPORTED_MEDIA_TYPE, "FILE_MISMATCH");
    let unsupported = (StatusCode::UNSUPPORTED_MEDIA_TYPE, "UNSUPPORTED_FILE");
    let docx = ooxml("word/document.xml");
    for (name, mime, content, (status, code)) in [
        ("a.pdf", PDF_MIME, &b"MZ program"[..], unsupported),
        ("a.exe", PDF_MIME, PDF, mismatch),
        ("a.pdf", "image/png", PDF, mismatch),
        ("a.docx", "application/octet-stream", &docx, unsupported),
        (
            "a.pdf",
            PDF_MIME,
            b"",
            (StatusCode::UNPROCESSABLE_ENTITY, "EMPTY_FILE"),
        ),
        (
            "a.docx",
            "",
            b"PK\x03\x04",
            (StatusCode::UNPROCESSABLE_ENTITY, "CORRUPT_FILE"),
        ),
    ] {
        app.upload(&client, name, mime, content)
            .await
            .assert_error(status, code);
    }
    assert!(app.stored_files(&client).is_empty());
    // Upload yang ditolak tidak memulai masa simpan.
    assert!(app.call(&client, Method::GET, "").await.json()["job"]["expires_at"].is_null());

    for (tool, name, part) in [
        ("docx-to-pdf", "a.docx", "word/document.xml"),
        ("xlsx-to-pdf", "a.xlsx", "xl/workbook.xml"),
        ("pptx-to-pdf", "a.pptx", "ppt/presentation.xml"),
    ] {
        let client = app.create_job(tool).await;
        let reply = app.upload(&client, name, "", &ooxml(part)).await;
        assert_eq!(reply.status, StatusCode::CREATED, "{tool}");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn size_and_count_limits_are_enforced(pool: PgPool) {
    let limits = [
        ("MAX_UPLOAD_MB", "1"),
        ("MAX_JOB_MB", "2"),
        ("MAX_FILES_PER_JOB", "3"),
    ];
    let app = TestApp::new(pool, &limits).await;
    let sized = |bytes: usize| {
        let mut content = PDF.to_vec();
        content.resize(bytes, b' ');
        content
    };
    const MB: usize = 1024 * 1024;

    let client = app.create_job("merge").await;
    for bytes in [MB + 1, 3 * MB] {
        let reply = app.upload(&client, "a.pdf", PDF_MIME, &sized(bytes)).await;
        reply.assert_error(StatusCode::PAYLOAD_TOO_LARGE, "FILE_TOO_LARGE");
    }
    assert!(app.stored_files(&client).is_empty());

    for _ in 0..2 {
        let reply = app.upload(&client, "a.pdf", PDF_MIME, &sized(MB)).await;
        assert_eq!(reply.status, StatusCode::CREATED);
    }
    let reply = app.upload(&client, "a.pdf", PDF_MIME, PDF).await;
    reply.assert_error(StatusCode::PAYLOAD_TOO_LARGE, "JOB_TOO_LARGE");
    assert_eq!(app.stored_files(&client).len(), 2);

    // Upload bersamaan tidak boleh melewati batas jumlah.
    let client = app.create_job("merge").await;
    let replies = tokio::join!(
        app.upload(&client, "1.pdf", PDF_MIME, PDF),
        app.upload(&client, "2.pdf", PDF_MIME, PDF),
        app.upload(&client, "3.pdf", PDF_MIME, PDF),
        app.upload(&client, "4.pdf", PDF_MIME, PDF),
        app.upload(&client, "5.pdf", PDF_MIME, PDF),
    );
    let statuses = [
        replies.0.status,
        replies.1.status,
        replies.2.status,
        replies.3.status,
        replies.4.status,
    ];
    assert_eq!(
        statuses
            .iter()
            .filter(|s| **s == StatusCode::CREATED)
            .count(),
        3
    );
    assert_eq!(app.stored_files(&client).len(), 3);

    let client = app.create_job("compress").await;
    assert_eq!(
        app.upload(&client, "1.pdf", PDF_MIME, PDF).await.status,
        StatusCode::CREATED
    );
    let reply = app.upload(&client, "2.pdf", PDF_MIME, PDF).await;
    reply.assert_error(StatusCode::CONFLICT, "TOO_MANY_FILES");
}

#[sqlx::test(migrations = "../../migrations")]
async fn later_activity_never_extends_expiry(pool: PgPool) {
    let app = TestApp::new(pool.clone(), &[]).await;
    let client = app.create_job("merge").await;
    let first = app.upload(&client, "1.pdf", PDF_MIME, PDF).await.json();
    let (seconds,): (f64,) = sqlx::query_as(
        "SELECT extract(epoch FROM expires_at - first_upload_at)::float8 FROM processing_jobs",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(seconds, 1800.0);

    let second = app.upload(&client, "2.pdf", PDF_MIME, PDF).await.json();
    assert_eq!(second["job"]["expires_at"], first["job"]["expires_at"]);

    let id = first["file"]["id"].as_str().unwrap();
    app.call(&client, Method::GET, &format!("/download/{id}"))
        .await;
    let removed = app
        .call(&client, Method::DELETE, &format!("/files/{id}"))
        .await;
    assert_eq!(removed.status, StatusCode::NO_CONTENT);
    assert_eq!(app.stored_files(&client).len(), 1);
    let detail = app.call(&client, Method::GET, "").await.json();
    assert_eq!(detail["job"]["expires_at"], first["job"]["expires_at"]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn everything_is_refused_after_expiry(pool: PgPool) {
    let app = TestApp::new(pool.clone(), &[]).await;
    let client = app.create_job("merge").await;
    let file = app.upload(&client, "a.pdf", PDF_MIME, PDF).await.json();
    let id = file["file"]["id"].as_str().unwrap();
    let download = format!("/download/{id}");

    age_job(&pool, &client, 29).await;
    assert_eq!(
        app.call(&client, Method::GET, &download).await.status,
        StatusCode::OK
    );

    age_job(&pool, &client, 1).await;
    for (method, path) in [
        (Method::GET, download.clone()),
        (Method::GET, String::new()),
        (Method::GET, "/files".into()),
        (Method::DELETE, format!("/files/{id}")),
        (Method::DELETE, String::new()),
    ] {
        let reply = app.call(&client, method, &path).await;
        reply.assert_error(StatusCode::GONE, "JOB_EXPIRED");
    }
    let reply = app.upload(&client, "b.pdf", PDF_MIME, PDF).await;
    reply.assert_error(StatusCode::GONE, "JOB_EXPIRED");
    // Akses tertutup walaupun file fisiknya masih ada.
    assert_eq!(app.stored_files(&client).len(), 1);

    let idle = app.create_job("merge").await;
    age_job(&pool, &idle, 30).await;
    let reply = app.upload(&idle, "a.pdf", PDF_MIME, PDF).await;
    reply.assert_error(StatusCode::GONE, "JOB_EXPIRED");
}

#[sqlx::test(migrations = "../../migrations")]
async fn upload_that_outlives_its_job_is_discarded(pool: PgPool) {
    let app = TestApp::new(pool.clone(), &[]).await;
    let client = app.create_job("merge").await;
    app.upload(&client, "a.pdf", PDF_MIME, PDF).await;

    // Job kedaluwarsa setelah otorisasi, saat isi file masih dikirim.
    let (aged_pool, aged_client) = (pool.clone(), client.clone());
    let head = Bytes::from_static(
        b"--batas\r\nContent-Disposition: form-data; name=\"file\"; filename=\"b.pdf\"\r\n\r\n%PDF-1",
    );
    let tail = stream::once(async move {
        age_job(&aged_pool, &aged_client, 30).await;
        Ok::<_, std::io::Error>(Bytes::from_static(b".7\r\n--batas--\r\n"))
    });
    let body = Body::from_stream(stream::iter([Ok(head)]).chain(tail));
    app.upload_raw(&client, body)
        .await
        .assert_error(StatusCode::GONE, "JOB_EXPIRED");
    assert_eq!(app.stored_files(&client).len(), 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn slow_or_excess_uploads_are_stopped(pool: PgPool) {
    let app = TestApp::new(
        pool,
        &[
            ("UPLOAD_TIMEOUT_SECS", "3"),
            ("MAX_CONCURRENT_UPLOADS", "1"),
        ],
    )
    .await;
    let client = app.create_job("merge").await;
    let head = Bytes::from_static(
        b"--batas\r\nContent-Disposition: form-data; name=\"file\"; filename=\"a.pdf\"\r\n\r\n%PDF-",
    );
    let stalled =
        Body::from_stream(stream::iter([Ok::<_, std::io::Error>(head)]).chain(stream::pending()));
    let (slow, busy) = tokio::join!(app.upload_raw(&client, stalled), async {
        tokio::time::sleep(std::time::Duration::from_millis(300)).await;
        app.upload(&client, "b.pdf", PDF_MIME, PDF).await
    });
    slow.assert_error(StatusCode::REQUEST_TIMEOUT, "UPLOAD_TIMEOUT");
    busy.assert_error(StatusCode::SERVICE_UNAVAILABLE, "SERVER_BUSY");
    assert!(app.stored_files(&client).is_empty());
    let reply = app.upload(&client, "b.pdf", PDF_MIME, PDF).await;
    assert_eq!(reply.status, StatusCode::CREATED);
}

#[sqlx::test(migrations = "../../migrations")]
async fn cancelled_job_is_closed_immediately(pool: PgPool) {
    let app = TestApp::new(pool, &[]).await;
    let client = app.create_job("merge").await;
    app.upload(&client, "a.pdf", PDF_MIME, PDF).await;
    let reply = app.call(&client, Method::DELETE, "").await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    assert!(
        reply.headers[header::SET_COOKIE]
            .to_str()
            .unwrap()
            .contains("Max-Age=0")
    );
    app.call(&client, Method::GET, "")
        .await
        .assert_error(StatusCode::GONE, "JOB_CANCELLED");
    let reply = app.upload(&client, "b.pdf", PDF_MIME, PDF).await;
    reply.assert_error(StatusCode::GONE, "JOB_CANCELLED");
}

#[sqlx::test(migrations = "../../migrations")]
async fn one_visitor_cannot_use_up_the_server(pool: PgPool) {
    let app = TestApp::new(
        pool,
        &[
            ("REQUESTS_PER_MINUTE", "30"),
            ("MAX_JOB_MB", "1"),
            ("MAX_UPLOAD_MB", "1"),
            ("UPLOAD_QUOTA_MB", "1"),
        ],
    )
    .await;
    // Tanpa proxy tepercaya, header ini tidak boleh memberi jatah baru.
    let forged = |n: u8| {
        Request::get("/api/tools")
            .header("x-forwarded-for", format!("198.51.100.{n}"))
            .body(Body::empty())
            .unwrap()
    };
    let mut big = PDF.to_vec();
    big.resize(1024 * 1024, b' ');
    // Kuota terisi terus, jadi unggahan kedua masih boleh mengambil saldo yang tersisa.
    let mut statuses = Vec::new();
    for _ in 0..3 {
        let client = app.create_job("merge").await;
        let reply = app.upload(&client, "a.pdf", PDF_MIME, &big).await;
        statuses.push(reply.status.as_u16());
    }
    assert_eq!(statuses, [201, 201, 429]);

    let mut refused = None;
    for n in 0..30 {
        let reply = app.send(forged(n)).await;
        if reply.status != StatusCode::OK {
            refused = Some((n, reply));
            break;
        }
    }
    let (after, reply) = refused.expect("batas request tidak bekerja");
    assert!(after >= 23, "{after}");
    reply.assert_error(StatusCode::TOO_MANY_REQUESTS, "RATE_LIMITED");
    let wait: u64 = reply.headers[header::RETRY_AFTER]
        .to_str()
        .unwrap()
        .parse()
        .unwrap();
    assert!((1..=2).contains(&wait), "{wait}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_nearly_full_disk_refuses_new_work(pool: PgPool) {
    let app = TestApp::new(pool, &[]).await;
    let client = app.create_job("compress").await;
    let reply = app.upload(&client, "a.pdf", PDF_MIME, PDF).await;
    let file = reply.json()["file"]["id"].clone();
    // Sisa disk tidak mungkin mencapai batas ini.
    let mut config = (*app.state.config).clone();
    config.min_free_disk_bytes = u64::MAX;
    let full = AppState::new(app.state.pool.clone(), config);
    let full = TestApp {
        router: build_router(full.clone()).unwrap(),
        state: full,
        root: std::path::PathBuf::from("tidak-ada"),
    };
    let request = Request::post("/api/jobs")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(r#"{"tool":"merge"}"#))
        .unwrap();
    for reply in [
        full.send(request).await,
        full.upload(&client, "a.pdf", PDF_MIME, PDF).await,
        full.process(&client, &json!({"tool": "compress", "preset": "light"}))
            .await,
    ] {
        reply.assert_error(StatusCode::SERVICE_UNAVAILABLE, "STORAGE_FULL");
    }
    assert_eq!(app.workspaces(), 1);
    // File yang sudah ada tetap bisa diambil.
    let path = format!("/download/{}", file.as_str().unwrap());
    assert_eq!(
        full.call(&client, Method::GET, &path).await.status,
        StatusCode::OK
    );
}
