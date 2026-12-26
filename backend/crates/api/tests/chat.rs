//! Uji asisten terhadap server tiruan, tanpa menghubungi Cloudflare.

#![allow(clippy::unwrap_used)]

mod common;

use std::{
    io::{Read, Write},
    net::TcpListener,
    sync::mpsc::{Receiver, channel},
};

use axum::{
    body::Body,
    http::{Request, StatusCode, header},
};
use common::{Reply, TestApp};
use serde_json::{Value, json};
use sqlx::PgPool;

const ACCOUNT: (&str, &str) = ("CLOUDFLARE_ACCOUNT_ID", "0123456789abcdef0123456789abcdef");
const TOKEN: (&str, &str) = ("CLOUDFLARE_API_TOKEN", "kunci-rahasia");

/// Menjawab setiap request dengan balasan yang sama dan meneruskan isi request-nya.
fn upstream(status: &'static str, body: String) -> (String, Receiver<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let (sender, requests) = channel();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let mut request = Vec::new();
            let mut chunk = [0; 4096];
            loop {
                let count = stream.read(&mut chunk).unwrap();
                request.extend_from_slice(&chunk[..count]);
                let text = String::from_utf8_lossy(&request);
                let done = text.split_once("\r\n\r\n").is_some_and(|(head, sent)| {
                    let head = head.to_lowercase();
                    let length = head.split("content-length: ").nth(1).unwrap();
                    sent.len() >= length.lines().next().unwrap().parse().unwrap()
                });
                if done || count == 0 {
                    break;
                }
            }
            let _ = sender.send(String::from_utf8(request).unwrap());
            let length = body.len();
            write!(
                stream,
                "HTTP/1.1 {status}\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n{body}"
            )
            .unwrap();
        }
    });
    (url, requests)
}

fn completion(answer: &str) -> String {
    json!({ "choices": [{ "message": { "role": "assistant", "content": answer } }] }).to_string()
}

async fn ask(app: &TestApp, language: &str, body: Value) -> Reply {
    let request = Request::post("/api/chat")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::ACCEPT_LANGUAGE, language)
        .body(Body::from(body.to_string()))
        .unwrap();
    app.send(request).await
}

#[sqlx::test(migrations = "../../migrations")]
async fn assistant_is_off_without_credentials(pool: PgPool) {
    let app = TestApp::new(pool, &[]).await;
    assert_eq!(app.get("/api/tools").await.json()["assistant"], false);
    ask(&app, "id", json!({ "question": "halo" }))
        .await
        .assert_error(StatusCode::NOT_FOUND, "NOT_FOUND");
}

#[sqlx::test(migrations = "../../migrations")]
async fn questions_are_answered_with_facts_and_history(pool: PgPool) {
    let (url, requests) = upstream("200 OK", completion(" Pakai **Gabung PDF** ya! "));
    let overrides = [ACCOUNT, TOKEN, ("CLOUDFLARE_API_URL", url.as_str())];
    let app = TestApp::new(pool, &overrides).await;
    assert_eq!(app.get("/api/tools").await.json()["assistant"], true);
    let body = json!({
        "question": "terus gimana?",
        "history": [{ "question": "mau nyatuin bab skripsi", "answer": "Bisa kok!" }]
    });
    let reply = ask(&app, "id", body).await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.json(), json!({ "answer": "Pakai Gabung PDF ya!" }));

    let request = requests.recv().unwrap();
    let (head, sent) = request.split_once("\r\n\r\n").unwrap();
    assert!(head.contains("Bearer kunci-rahasia"));
    let sent: Value = serde_json::from_str(sent).unwrap();
    let messages = sent["messages"].as_array().unwrap();
    let roles: Vec<_> = messages
        .iter()
        .map(|m| m["role"].as_str().unwrap())
        .collect();
    assert_eq!(roles, ["system", "user", "assistant", "user"]);
    assert_eq!(messages[3]["content"], "terus gimana?");
    let system = messages[0]["content"].as_str().unwrap();
    assert!(
        system.contains("- Gabung PDF:") && system.contains("50 MB") && system.contains("30 min")
    );

    ask(&app, "en", json!({ "question": "hi" })).await;
    assert!(requests.recv().unwrap().contains("- Merge PDF:"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn upstream_failures_stay_private(pool: PgPool) {
    for (status, body) in [
        ("429 Too Many Requests", "kunci-rahasia habis".to_owned()),
        ("200 OK", "bukan json".to_owned()),
        ("200 OK", completion("  ")),
    ] {
        let (url, _requests) = upstream(status, body);
        let overrides = [ACCOUNT, TOKEN, ("CLOUDFLARE_API_URL", url.as_str())];
        let app = TestApp::new(pool.clone(), &overrides).await;
        let reply = ask(&app, "id", json!({ "question": "halo" })).await;
        reply.assert_error(StatusCode::SERVICE_UNAVAILABLE, "SERVICE_UNAVAILABLE");
        assert!(!reply.json().to_string().contains("rahasia"));
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn questions_are_checked_and_limited(pool: PgPool) {
    let (url, requests) = upstream("200 OK", completion("Halo!"));
    let overrides = [ACCOUNT, TOKEN, ("CLOUDFLARE_API_URL", url.as_str())];
    let app = TestApp::new(pool.clone(), &overrides).await;
    let old = json!({ "question": "a", "answer": "b" });
    for body in [
        json!({ "question": "  " }),
        json!({ "question": "a".repeat(201) }),
        json!({ "question": "a", "history": [old, old, old] }),
        json!({ "question": "a", "history": [{ "question": "a", "answer": "b".repeat(601) }] }),
    ] {
        ask(&app, "id", body)
            .await
            .assert_error(StatusCode::BAD_REQUEST, "INVALID_REQUEST");
    }
    assert!(requests.try_recv().is_err());

    for _ in 0..20 {
        let reply = ask(&app, "id", json!({ "question": "halo" })).await;
        assert_eq!(reply.status, StatusCode::OK);
    }
    let reply = ask(&app, "id", json!({ "question": "halo" })).await;
    reply.assert_error(StatusCode::TOO_MANY_REQUESTS, "RATE_LIMITED");
    assert!(reply.headers.contains_key(header::RETRY_AFTER));

    // Batas harian berlaku untuk semua pengunjung bersama-sama.
    let [account, token, url] = overrides;
    let daily = [account, token, url, ("ASSISTANT_DAILY_LIMIT", "1")];
    let app = TestApp::new(pool, &daily).await;
    let reply = ask(&app, "id", json!({ "question": "halo" })).await;
    assert_eq!(reply.status, StatusCode::OK);
    ask(&app, "id", json!({ "question": "halo" }))
        .await
        .assert_error(StatusCode::TOO_MANY_REQUESTS, "RATE_LIMITED");
}
