#![allow(dead_code, clippy::unwrap_used)]

use std::path::PathBuf;

use axum::{
    Router,
    body::{Body, Bytes},
    http::{HeaderMap, Method, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use pdf_studio_api::{AppState, build_router};
use pdf_studio_core::config::Config;
use serde_json::Value;
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

pub const PDF: &[u8] = b"%PDF-1.7\n1 0 obj<<>>endobj\ntrailer<<>>\n%%EOF\n";
pub const PDF_MIME: &str = "application/pdf";

/// Memundurkan waktu job tanpa mematikan aturan expiry selain trigger untuk satu transaksi.
pub async fn age_job(pool: &PgPool, client: &Client, minutes: i32) {
    let id = Uuid::parse_str(&client.id).unwrap();
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SET LOCAL session_replication_role = replica")
        .execute(&mut *tx)
        .await
        .unwrap();
    for sql in [
        "UPDATE processing_jobs SET first_upload_at = first_upload_at - make_interval(mins => $2),
             expires_at = expires_at - make_interval(mins => $2),
             abandon_at = abandon_at - make_interval(mins => $2) WHERE id = $1",
        "UPDATE job_files SET expires_at = expires_at - make_interval(mins => $2) WHERE job_id = $1",
    ] {
        sqlx::query(sql)
            .bind(id)
            .bind(minutes)
            .execute(&mut *tx)
            .await
            .unwrap();
    }
    tx.commit().await.unwrap();
}

pub struct TestApp {
    pub router: Router,
    pub state: AppState,
    pub root: PathBuf,
}

impl Drop for TestApp {
    fn drop(&mut self) {
        // Hanya folder acak yang dibuat test ini.
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

pub struct Reply {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub bytes: Bytes,
}

impl Reply {
    pub fn json(&self) -> Value {
        serde_json::from_slice(&self.bytes).unwrap_or(Value::Null)
    }

    #[track_caller]
    pub fn assert_error(&self, status: StatusCode, code: &str) {
        assert_eq!(
            (self.status, &self.json()["error"]["code"]),
            (status, &Value::from(code))
        );
    }
}

/// Akses ke satu job, seperti yang dimiliki satu browser.
#[derive(Clone)]
pub struct Client {
    pub id: String,
    pub token: String,
}

impl TestApp {
    pub async fn new(pool: PgPool, overrides: &[(&str, &str)]) -> Self {
        let root = std::env::temp_dir().join(format!("pdf-studio-test-{}", Uuid::new_v4()));
        let config = Config::from_lookup(|key| {
            if let Some((_, value)) = overrides.iter().find(|(name, _)| *name == key) {
                return Some((*value).into());
            }
            match key {
                "APP_ENV" => Some("development".into()),
                "DATABASE_URL" => Some("postgres://unused".into()),
                "STORAGE_ROOT" => Some(root.display().to_string()),
                "CORS_ALLOWED_ORIGINS" => Some("http://localhost:5173".into()),
                _ => None,
            }
        })
        .unwrap();
        let state = AppState::new(pool, config);
        state.storage.prepare().await.unwrap();
        Self {
            router: build_router(state.clone()).unwrap(),
            state,
            root,
        }
    }

    pub async fn send(&self, request: Request<Body>) -> Reply {
        let response = self.router.clone().oneshot(request).await.unwrap();
        let (parts, body) = response.into_parts();
        let bytes = body.collect().await.unwrap().to_bytes();
        Reply {
            status: parts.status,
            headers: parts.headers,
            bytes,
        }
    }

    pub async fn get(&self, uri: &str) -> Reply {
        self.send(Request::get(uri).body(Body::empty()).unwrap())
            .await
    }

    pub async fn create_job(&self, tool: &str) -> Client {
        let request = Request::post("/api/jobs")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(format!(r#"{{"tool":"{tool}"}}"#)))
            .unwrap();
        let reply = self.send(request).await;
        assert_eq!(reply.status, StatusCode::CREATED);
        let cookie = reply.headers[header::SET_COOKIE].to_str().unwrap();
        let token = cookie.split(['=', ';']).nth(1).unwrap().to_owned();
        Client {
            id: reply.json()["id"].as_str().unwrap().to_owned(),
            token,
        }
    }

    pub async fn call(&self, client: &Client, method: Method, path: &str) -> Reply {
        let request = Request::builder()
            .method(method)
            .uri(format!("/api/jobs/{}{path}", client.id))
            .header(header::COOKIE, format!("lain=1; pdf_job={}", client.token))
            .body(Body::empty())
            .unwrap();
        self.send(request).await
    }

    pub async fn process(&self, client: &Client, options: &Value) -> Reply {
        let request = Request::post(format!("/api/jobs/{}/process", client.id))
            .header(header::AUTHORIZATION, format!("Bearer {}", client.token))
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(options.to_string()))
            .unwrap();
        self.send(request).await
    }

    pub async fn upload(&self, client: &Client, name: &str, mime: &str, content: &[u8]) -> Reply {
        self.upload_to(client, "files", name, mime, content).await
    }

    pub async fn upload_to(
        &self,
        client: &Client,
        target: &str,
        name: &str,
        mime: &str,
        content: &[u8],
    ) -> Reply {
        let mut body = format!(
            "--batas\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{name}\"\r\n\
             Content-Type: {mime}\r\n\r\n"
        )
        .into_bytes();
        body.extend_from_slice(content);
        body.extend_from_slice(b"\r\n--batas--\r\n");
        self.post_form(client, target, Body::from(body)).await
    }

    pub async fn upload_raw(&self, client: &Client, body: Body) -> Reply {
        self.post_form(client, "files", body).await
    }

    async fn post_form(&self, client: &Client, target: &str, body: Body) -> Reply {
        let request = Request::post(format!("/api/jobs/{}/{target}", client.id))
            .header(header::AUTHORIZATION, format!("Bearer {}", client.token))
            .header(header::CONTENT_TYPE, "multipart/form-data; boundary=batas")
            .body(body)
            .unwrap();
        self.send(request).await
    }

    /// Jumlah folder job di storage.
    pub fn workspaces(&self) -> usize {
        std::fs::read_dir(&self.root)
            .unwrap()
            .filter(|entry| entry.as_ref().unwrap().path().is_dir())
            .count()
    }

    /// Semua file yang benar-benar ada di workspace job.
    pub fn stored_files(&self, client: &Client) -> Vec<PathBuf> {
        ["incoming", "input", "work", "output"]
            .iter()
            .flat_map(|dir| std::fs::read_dir(self.root.join(&client.id).join(dir)).unwrap())
            .map(|entry| entry.unwrap().path())
            .collect()
    }
}
