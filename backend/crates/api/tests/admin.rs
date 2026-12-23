//! Login, hak akses, pengaturan, dan laporan admin.

#![allow(clippy::unwrap_used)]

mod common;

use axum::{
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use common::{Client, PDF, PDF_MIME, Reply, TestApp, age_job};
use pdf_studio_core::{
    auth::Secret, cleanup::worker::CleanupWorker, repositories::admin::AdminRole, services::admin,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

async fn call(app: &TestApp, method: Method, path: &str, cookie: &str, body: Value) -> Reply {
    let request = Request::builder()
        .method(method)
        .uri(format!("/api/admin{path}"))
        .header(header::COOKIE, format!("pdf_admin={cookie}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    app.send(request).await
}

async fn read(app: &TestApp, path: &str, cookie: &str) -> Value {
    let reply = call(app, Method::GET, path, cookie, Value::Null).await;
    assert_eq!(reply.status, StatusCode::OK, "{path}");
    reply.json()
}

async fn login(app: &TestApp, username: &str, password: &str) -> Reply {
    let body = json!({ "username": username, "password": password });
    call(app, Method::POST, "/login", "", body).await
}

fn cookie_of(reply: &Reply) -> String {
    let cookie = reply.headers[header::SET_COOKIE].to_str().unwrap();
    cookie.split(['=', ';']).nth(1).unwrap().to_owned()
}

async fn account(app: &TestApp, name: &str, role: AdminRole) -> (String, Secret) {
    let password = admin::create_account(&app.state.pool, name, role)
        .await
        .unwrap();
    let reply = login(app, name, password.expose()).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    (cookie_of(&reply), password)
}

/// Menutup job dengan hasil tertentu tanpa menjalankan engine.
async fn finish(pool: &PgPool, client: &Client, status: &str, code: Option<&str>) {
    sqlx::query(
        "UPDATE processing_jobs SET status = $2, outcome = $2, error_code = $3,
             started_at = now() - interval '2 seconds', completed_at = now() WHERE id = $1",
    )
    .bind(Uuid::parse_str(&client.id).unwrap())
    .bind(status)
    .bind(code)
    .execute(pool)
    .await
    .unwrap();
}

async fn job(app: &TestApp, tool: &str, files: usize) -> Client {
    let client = app.create_job(tool).await;
    for _ in 0..files {
        let reply = app.upload(&client, "gaji-rahasia.pdf", PDF_MIME, PDF).await;
        assert_eq!(reply.status, StatusCode::CREATED);
    }
    client
}

#[sqlx::test(migrations = "../../migrations")]
async fn every_admin_endpoint_needs_a_session(pool: PgPool) {
    let app = TestApp::new(pool, &[]).await;
    let forged = "0".repeat(64);
    for (method, path) in [
        (Method::POST, "/logout"),
        (Method::GET, "/me"),
        (Method::POST, "/password"),
        (Method::GET, "/overview"),
        (Method::GET, "/jobs"),
        (Method::GET, "/errors"),
        (Method::GET, "/activity"),
        (Method::GET, "/settings"),
        (Method::PUT, "/settings"),
    ] {
        for cookie in ["", "bukan-token", &forged] {
            call(&app, method.clone(), path, cookie, json!({}))
                .await
                .assert_error(StatusCode::UNAUTHORIZED, "NOT_SIGNED_IN");
        }
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn login_opens_a_session_that_logout_really_closes(pool: PgPool) {
    let app = TestApp::new(pool, &[]).await;
    let password = admin::create_account(&app.state.pool, "Admin", AdminRole::Admin)
        .await
        .unwrap();
    for (name, attempt) in [("admin", "salah"), ("tidak-ada", password.expose())] {
        login(&app, name, attempt)
            .await
            .assert_error(StatusCode::UNAUTHORIZED, "INVALID_LOGIN");
    }
    let reply = login(&app, "admin", password.expose()).await;
    let header = reply.headers[header::SET_COOKIE].to_str().unwrap();
    for part in ["HttpOnly", "SameSite=Strict", "Path=/api/admin"] {
        assert!(header.contains(part), "{header}");
    }
    let cookie = cookie_of(&reply);
    let me = read(&app, "/me", &cookie).await;
    assert_eq!(
        (&me["username"], &me["role"]),
        (&json!("Admin"), &json!("admin"))
    );

    // Database hanya menyimpan hash, baik untuk password maupun token.
    let stored: String = sqlx::query_scalar("SELECT password_hash FROM admin_users")
        .fetch_one(&app.state.pool)
        .await
        .unwrap();
    assert!(stored.starts_with("$argon2id$") && !stored.contains(password.expose()));

    let reply = call(&app, Method::POST, "/logout", &cookie, Value::Null).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    call(&app, Method::GET, "/me", &cookie, Value::Null)
        .await
        .assert_error(StatusCode::UNAUTHORIZED, "NOT_SIGNED_IN");
}

#[sqlx::test(migrations = "../../migrations")]
async fn production_cookie_requires_https(pool: PgPool) {
    let overrides = [
        ("APP_ENV", "production"),
        ("CORS_ALLOWED_ORIGINS", "https://pdf.example"),
    ];
    let app = TestApp::new(pool, &overrides).await;
    let password = admin::create_account(&app.state.pool, "admin", AdminRole::Admin)
        .await
        .unwrap();
    let reply = login(&app, "admin", password.expose()).await;
    let header = reply.headers[header::SET_COOKIE].to_str().unwrap();
    assert!(header.ends_with("; Secure"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn guessing_is_stopped_even_for_unknown_names(pool: PgPool) {
    let app = TestApp::new(pool, &[]).await;
    let password = admin::create_account(&app.state.pool, "admin", AdminRole::Admin)
        .await
        .unwrap();
    for name in ["admin", "tidak-ada"] {
        for _ in 0..10 {
            login(&app, name, "tebakan")
                .await
                .assert_error(StatusCode::UNAUTHORIZED, "INVALID_LOGIN");
        }
        login(&app, name, password.expose())
            .await
            .assert_error(StatusCode::TOO_MANY_REQUESTS, "TOO_MANY_ATTEMPTS");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn expired_sessions_and_disabled_accounts_are_refused(pool: PgPool) {
    let app = TestApp::new(pool, &[]).await;
    let (cookie, password) = account(&app, "admin", AdminRole::Admin).await;
    sqlx::query("UPDATE admin_users SET is_active = false")
        .execute(&app.state.pool)
        .await
        .unwrap();
    call(&app, Method::GET, "/me", &cookie, Value::Null)
        .await
        .assert_error(StatusCode::UNAUTHORIZED, "NOT_SIGNED_IN");
    login(&app, "admin", password.expose())
        .await
        .assert_error(StatusCode::UNAUTHORIZED, "INVALID_LOGIN");

    sqlx::query("UPDATE admin_users SET is_active = true")
        .execute(&app.state.pool)
        .await
        .unwrap();
    sqlx::query(
        "UPDATE admin_sessions SET created_at = now() - interval '9 hours',
             expires_at = now() - interval '1 hour'",
    )
    .execute(&app.state.pool)
    .await
    .unwrap();
    call(&app, Method::GET, "/me", &cookie, Value::Null)
        .await
        .assert_error(StatusCode::UNAUTHORIZED, "NOT_SIGNED_IN");
}

#[sqlx::test(migrations = "../../migrations")]
async fn changing_the_password_closes_other_sessions(pool: PgPool) {
    let app = TestApp::new(pool, &[]).await;
    let (cookie, password) = account(&app, "admin", AdminRole::Admin).await;
    let other = cookie_of(&login(&app, "admin", password.expose()).await);
    let change = |current: &str, new: &str| {
        let body = json!({ "current": current, "new": new });
        call(&app, Method::POST, "/password", &cookie, body)
    };
    change("salah", "password baru yang panjang")
        .await
        .assert_error(StatusCode::UNPROCESSABLE_ENTITY, "WRONG_PASSWORD");
    change(password.expose(), "pendek")
        .await
        .assert_error(StatusCode::UNPROCESSABLE_ENTITY, "WEAK_PASSWORD");
    let reply = change(password.expose(), "password baru yang panjang").await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);

    read(&app, "/me", &cookie).await;
    call(&app, Method::GET, "/me", &other, Value::Null)
        .await
        .assert_error(StatusCode::UNAUTHORIZED, "NOT_SIGNED_IN");
    login(&app, "admin", password.expose())
        .await
        .assert_error(StatusCode::UNAUTHORIZED, "INVALID_LOGIN");
    let reply = login(&app, "admin", "password baru yang panjang").await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
}

#[sqlx::test(migrations = "../../migrations")]
async fn settings_apply_to_new_uploads_only(pool: PgPool) {
    let app = TestApp::new(pool, &[("MAX_UPLOAD_MB", "5")]).await;
    let (cookie, _) = account(&app, "admin", AdminRole::Admin).await;
    let (viewer, _) = account(&app, "tamu", AdminRole::Viewer).await;
    let before = job(&app, "merge", 1).await;
    let put = |cookie: String, mb: u64, minutes: u32| {
        let body = json!({ "max_upload_mb": mb, "retention_minutes": minutes });
        let app = &app;
        async move { call(app, Method::PUT, "/settings", &cookie, body).await }
    };
    put(viewer.clone(), 1, 10)
        .await
        .assert_error(StatusCode::FORBIDDEN, "FORBIDDEN");
    for (mb, minutes) in [(0, 10), (6, 10), (1, 4), (1, 31)] {
        put(cookie.clone(), mb, minutes)
            .await
            .assert_error(StatusCode::UNPROCESSABLE_ENTITY, "INVALID_OPTIONS");
    }
    assert_eq!(put(cookie.clone(), 1, 10).await.status, StatusCode::OK);

    let limits = app.get("/api/tools").await.json()["limits"].clone();
    assert_eq!(limits["max_upload_bytes"], 1024 * 1024);
    assert_eq!(limits["retention_minutes"], 10);

    let after = job(&app, "merge", 1).await;
    let big = [PDF, &vec![b' '; 1024 * 1024][..]].concat();
    app.upload(&after, "besar.pdf", PDF_MIME, &big)
        .await
        .assert_error(StatusCode::PAYLOAD_TOO_LARGE, "FILE_TOO_LARGE");
    let minutes: Vec<i64> = sqlx::query_scalar(
        "SELECT (extract(epoch FROM expires_at - first_upload_at) / 60)::bigint
         FROM processing_jobs WHERE id = ANY($1) ORDER BY created_at",
    )
    .bind([&before, &after].map(|client| Uuid::parse_str(&client.id).unwrap()))
    .fetch_all(&app.state.pool)
    .await
    .unwrap();
    assert_eq!(minutes, [30, 10]);

    let log = read(&app, "/activity", &viewer).await;
    let change = &log["items"][0];
    assert_eq!(change["action"], "settings_changed");
    assert_eq!(change["metadata"]["before"]["max_upload_mb"], 5);
    assert_eq!(change["metadata"]["after"]["retention_minutes"], 10);
}

#[sqlx::test(migrations = "../../migrations")]
async fn reports_survive_cleanup_and_never_show_file_names(pool: PgPool) {
    let app = TestApp::new(pool.clone(), &[]).await;
    let (cookie, _) = account(&app, "admin", AdminRole::Admin).await;

    let merged = job(&app, "merge", 2).await;
    finish(&pool, &merged, "completed", None).await;
    let converted = job(&app, "pdf-to-docx", 1).await;
    finish(&pool, &converted, "completed", None).await;
    let failed = job(&app, "pdf-to-docx", 1).await;
    finish(&pool, &failed, "failed", Some("NEEDS_OCR")).await;
    let unused = job(&app, "merge", 1).await;
    let discarded = job(&app, "merge", 1).await;
    app.call(&discarded, Method::DELETE, "").await;

    let check = async |label: &str| {
        let overview = read(&app, "/overview?days=7", &cookie).await;
        let totals = &overview["usage"]["totals"];
        assert_eq!(totals["completed"], 2, "{label}");
        assert_eq!(totals["failed"], 1, "{label}");
        assert_eq!(totals["cancelled"], 1, "{label}");
        assert_eq!(totals["files"], 3, "{label}");
        let days = overview["usage"]["days"].as_array().unwrap();
        assert_eq!((days.len(), &days[6]["completed"]), (7, &json!(2)));
        assert_eq!(overview["usage"]["tools"][0]["tool"], "merge");

        let jobs = read(&app, "/jobs?state=completed", &cookie).await;
        assert_eq!(jobs["total"], 2, "{label}");
        assert_eq!(jobs["items"][1]["files"], 2);
        assert_eq!(jobs["items"][1]["duration_ms"], 2000);
        let errors = read(&app, "/errors", &cookie).await;
        assert_eq!(errors["processing"][0]["code"], "NEEDS_OCR");
        for body in [overview, jobs, errors, read(&app, "/jobs", &cookie).await] {
            assert!(!body.to_string().contains("rahasia"), "{label}");
        }
    };
    check("sebelum dibersihkan").await;

    // Pengguna menghapus hasilnya sendiri lebih awal; prosesnya tetap tercatat berhasil.
    app.call(&converted, Method::DELETE, "").await;
    for client in [&merged, &failed, &unused] {
        age_job(&pool, client, 31).await;
    }
    let cleaner = CleanupWorker::new(pool.clone(), app.state.storage.clone());
    assert_eq!(cleaner.run_once().await.unwrap().cleaned, 5);
    check("sesudah dibersihkan").await;
    let overview = read(&app, "/overview", &cookie).await;
    assert_eq!(overview["usage"]["totals"]["expired"], 1);
    assert_eq!(overview["now"]["stored"], 0);
    assert_eq!(overview["processing"], "down");

    let stats = app.get("/api/stats").await.json();
    assert_eq!(
        (&stats["files"], &stats["conversions"]),
        (&json!(3), &json!(1))
    );
    assert_eq!(stats["days"].as_array().unwrap().len(), 7);
    assert!((stats["success_rate"].as_f64().unwrap() - 2.0 / 3.0).abs() < 1e-9);
}

#[sqlx::test(migrations = "../../migrations")]
async fn jobs_can_be_filtered_by_tool_and_date(pool: PgPool) {
    let app = TestApp::new(pool.clone(), &[("UTC_OFFSET_HOURS", "7")]).await;
    let (cookie, _) = account(&app, "admin", AdminRole::Admin).await;
    for (tool, at) in [
        ("merge", "2026-03-01T16:59:59Z"),
        ("split", "2026-03-01T17:00:00Z"),
        ("split", "2026-03-02T17:00:00Z"),
    ] {
        let client = app.create_job(tool).await;
        sqlx::query("UPDATE processing_jobs SET created_at = $2::text::timestamptz WHERE id = $1")
            .bind(Uuid::parse_str(&client.id).unwrap())
            .bind(at)
            .execute(&pool)
            .await
            .unwrap();
    }
    for (query, total) in [
        ("", 3),
        ("?tool=split", 2),
        // Tanggal 2 Maret di UTC+7 dimulai pukul 17.00 UTC tanggal 1.
        ("?from=2026-03-02&to=2026-03-02", 1),
        ("?to=2026-03-01", 1),
        ("?tool=merge&from=2026-03-02", 0),
        ("?state=failed", 0),
    ] {
        let body = read(&app, &format!("/jobs{query}"), &cookie).await;
        assert_eq!(body["total"], total, "{query}");
        assert_eq!(body["items"].as_array().unwrap().len(), total, "{query}");
    }
    for query in ["/jobs?page=0", "/jobs?from=kemarin", "/overview?days=31"] {
        call(&app, Method::GET, query, &cookie, Value::Null)
            .await
            .assert_error(StatusCode::BAD_REQUEST, "INVALID_REQUEST");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn statistics_start_empty_instead_of_invented(pool: PgPool) {
    let app = TestApp::new(pool, &[]).await;
    let stats = app.get("/api/stats").await.json();
    assert_eq!(
        (&stats["files"], &stats["success_rate"]),
        (&json!(0), &Value::Null)
    );
}
