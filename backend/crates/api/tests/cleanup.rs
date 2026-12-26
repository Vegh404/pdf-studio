//! Membuktikan retensi: penghapusan, restart, retry, dan balapan dengan proses lain.

#![allow(clippy::unwrap_used)]

mod common;

use std::{path::Path, time::Duration};

use axum::http::{Method, StatusCode};
use common::{Client, PDF, PDF_MIME, TestApp, age_job};
use pdf_studio_core::{
    cleanup::worker::{CleanupWorker, Report},
    errors::AppError,
    repositories::{cleanup as cleanup_repo, jobs, tasks as task_repo},
    workers::tasks::{Outcome, Output, TaskWorker, Timing},
};
use sqlx::{PgPool, Row};
use tokio::sync::oneshot;
use uuid::Uuid;

const TIMING: Timing = Timing {
    lease: Duration::from_millis(1500),
    heartbeat: Duration::from_millis(100),
    stale_after: Duration::from_millis(700),
    grace: Duration::from_millis(300),
};

fn cleaner(app: &TestApp) -> CleanupWorker {
    CleanupWorker::new(app.state.pool.clone(), app.state.storage.clone())
}

fn processor(app: &TestApp) -> TaskWorker {
    TaskWorker::new(app.state.pool.clone(), app.state.storage.clone(), TIMING)
}

fn id_of(client: &Client) -> Uuid {
    Uuid::parse_str(&client.id).unwrap()
}

async fn job_with_file(app: &TestApp) -> Client {
    let client = app.create_job("merge").await;
    let reply = app.upload(&client, "rahasia.pdf", PDF_MIME, PDF).await;
    assert_eq!(reply.status, StatusCode::CREATED);
    client
}

async fn enqueue(app: &TestApp, client: &Client) {
    let mut tx = app.state.pool.begin().await.unwrap();
    jobs::lock(&mut tx, id_of(client)).await.unwrap();
    task_repo::enqueue(
        &mut tx,
        id_of(client),
        "process",
        &serde_json::json!({}),
        pdf_studio_core::language::Language::Id,
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
}

async fn status_of(pool: &PgPool, client: &Client) -> String {
    sqlx::query_scalar("SELECT status FROM processing_jobs WHERE id = $1")
        .bind(id_of(client))
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn retry_now(pool: &PgPool) {
    sqlx::query("UPDATE processing_jobs SET cleanup_next_attempt_at = now()")
        .execute(pool)
        .await
        .unwrap();
}

/// Membuat penghapusan gagal sampai nilai ini dibuang, seperti file yang dikunci program lain.
#[cfg(windows)]
struct Undeletable(#[allow(dead_code)] std::fs::File);
#[cfg(unix)]
struct Undeletable(std::path::PathBuf);

impl Undeletable {
    #[cfg(windows)]
    fn new(directory: &Path) -> Self {
        use std::os::windows::fs::OpenOptionsExt;
        let file = std::fs::read_dir(directory)
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        Self(
            std::fs::OpenOptions::new()
                .read(true)
                .share_mode(0)
                .open(file)
                .unwrap(),
        )
    }

    #[cfg(unix)]
    fn new(directory: &Path) -> Self {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(directory, std::fs::Permissions::from_mode(0o500)).unwrap();
        Self(directory.to_owned())
    }
}

#[cfg(unix)]
impl Drop for Undeletable {
    fn drop(&mut self) {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&self.0, std::fs::Permissions::from_mode(0o700));
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn expired_job_is_fully_removed_and_anonymised(pool: PgPool) {
    let app = TestApp::new(pool.clone(), &[]).await;
    let client = job_with_file(&app).await;
    let active = job_with_file(&app).await;
    let workspace = app.root.join(&client.id);
    // Artefak apa pun ikut terhapus, termasuk yang tidak tercatat di database.
    std::fs::create_dir_all(workspace.join("work/halaman/kecil")).unwrap();
    std::fs::write(workspace.join("work/halaman/kecil/1.png"), b"x").unwrap();
    std::fs::write(workspace.join("output/hasil.zip"), b"x").unwrap();

    assert_eq!(cleaner(&app).run_once().await.unwrap(), Report::default());
    assert!(workspace.exists());

    age_job(&pool, &client, 30).await;
    let report = cleaner(&app).run_once().await.unwrap();
    assert_eq!((report.expired, report.cleaned, report.failed), (1, 1, 0));
    assert!(!workspace.exists());
    assert_eq!(app.stored_files(&active).len(), 1);
    assert_eq!(
        app.call(&active, Method::GET, "").await.status,
        StatusCode::OK
    );

    let row = sqlx::query(
        "SELECT status, outcome, access_token_hash IS NULL AS no_token,
                metadata->>'input_files' AS inputs FROM processing_jobs WHERE id = $1",
    )
    .bind(id_of(&client))
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(row.get::<&str, _>("status"), "cleaned");
    assert_eq!(row.get::<&str, _>("outcome"), "expired");
    assert!(row.get::<bool, _>("no_token"));
    assert_eq!(row.get::<&str, _>("inputs"), "1");
    for table in ["job_files", "job_tasks", "processing_events"] {
        let sql = format!("SELECT count(*) FROM {table} WHERE job_id = $1");
        let left: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
            .bind(id_of(&client))
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(left, 0, "{table}");
    }
    app.call(&client, Method::GET, "")
        .await
        .assert_error(StatusCode::NOT_FOUND, "NOT_FOUND");
}

#[sqlx::test(migrations = "../../migrations")]
async fn cancelled_and_abandoned_jobs_are_removed(pool: PgPool) {
    let app = TestApp::new(pool.clone(), &[]).await;
    let cancelled = job_with_file(&app).await;
    app.call(&cancelled, Method::DELETE, "").await;
    let abandoned = app.create_job("merge").await;
    age_job(&pool, &abandoned, 30).await;
    assert_eq!(cleaner(&app).run_once().await.unwrap().cleaned, 2);
    assert_eq!(app.workspaces(), 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn failed_removal_is_recorded_and_retried(pool: PgPool) {
    let app = TestApp::new(pool.clone(), &[]).await;
    let stuck = job_with_file(&app).await;
    let normal = job_with_file(&app).await;
    let lock = Undeletable::new(&app.root.join(&stuck.id).join("input"));
    age_job(&pool, &stuck, 40).await;
    age_job(&pool, &normal, 30).await;

    // Satu job yang macet tidak menghalangi job lain.
    let report = cleaner(&app).run_once().await.unwrap();
    assert_eq!((report.cleaned, report.failed), (1, 1));
    let row = sqlx::query(
        "SELECT status, cleanup_status, cleanup_attempts, cleanup_last_error,
                cleanup_next_attempt_at > now() AS later FROM processing_jobs WHERE id = $1",
    )
    .bind(id_of(&stuck))
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(row.get::<&str, _>("status"), "cleaning");
    assert_eq!(row.get::<&str, _>("cleanup_status"), "retry");
    assert_eq!(row.get::<i32, _>("cleanup_attempts"), 1);
    assert!(row.get::<bool, _>("later"));
    let error = row.get::<&str, _>("cleanup_last_error");
    assert!(error.contains("storage remove workspace") && !error.contains(&stuck.id));
    app.call(&stuck, Method::GET, "")
        .await
        .assert_error(StatusCode::GONE, "JOB_EXPIRED");

    // Belum waktunya mencoba lagi.
    assert_eq!(cleaner(&app).run_once().await.unwrap(), Report::default());
    // Lima kali gagal menurunkan status kesehatan.
    for _ in 0..4 {
        retry_now(&pool).await;
        assert_eq!(cleaner(&app).run_once().await.unwrap().failed, 1);
    }
    cleanup_repo::heartbeat(&pool, "w", "cleanup", true)
        .await
        .unwrap();
    let health = app.get("/api/health/cleanup").await;
    assert_eq!(health.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(health.json()["status"], "degraded");

    drop(lock);
    retry_now(&pool).await;
    assert_eq!(cleaner(&app).run_once().await.unwrap().cleaned, 1);
    assert_eq!(app.workspaces(), 0);
    let health = app.get("/api/health/cleanup").await;
    assert_eq!(
        (health.status, &health.json()["status"]),
        (StatusCode::OK, &"up".into())
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn new_worker_takes_over_after_a_crash(pool: PgPool) {
    let app = TestApp::new(pool.clone(), &[]).await;
    let client = job_with_file(&app).await;
    age_job(&pool, &client, 30).await;

    // Worker pertama mengklaim lalu mati sebelum menghapus.
    cleanup_repo::expire_due(&pool).await.unwrap();
    let lost = cleanup_repo::claim(&pool, Duration::from_secs(300))
        .await
        .unwrap()
        .unwrap();
    // Selama klaimnya berlaku, tidak ada worker lain yang boleh mengambil job ini.
    assert_eq!(cleaner(&app).run_once().await.unwrap().cleaned, 0);
    assert!(app.root.join(&client.id).exists());

    retry_now(&pool).await;
    assert_eq!(cleaner(&app).run_once().await.unwrap().cleaned, 1);
    assert!(!app.root.join(&client.id).exists());
    // Worker lama yang ternyata masih hidup tidak bisa mengubah hasilnya.
    assert!(!cleanup_repo::finish(&pool, lost).await.unwrap());
}

#[sqlx::test(migrations = "../../migrations")]
async fn crash_after_deletion_still_completes(pool: PgPool) {
    let app = TestApp::new(pool.clone(), &[]).await;
    let client = job_with_file(&app).await;
    age_job(&pool, &client, 30).await;
    cleanup_repo::expire_due(&pool).await.unwrap();
    cleanup_repo::claim(&pool, Duration::from_secs(300))
        .await
        .unwrap()
        .unwrap();
    app.state
        .storage
        .remove_workspace(id_of(&client))
        .await
        .unwrap();

    retry_now(&pool).await;
    assert_eq!(cleaner(&app).run_once().await.unwrap().cleaned, 1);
    assert_eq!(status_of(&pool, &client).await, "cleaned");
}

#[sqlx::test(migrations = "../../migrations")]
async fn concurrent_workers_never_share_a_job(pool: PgPool) {
    let app = TestApp::new(pool.clone(), &[]).await;
    for _ in 0..12 {
        let client = job_with_file(&app).await;
        age_job(&pool, &client, 30).await;
    }
    let (a, b, c) = (cleaner(&app), cleaner(&app), cleaner(&app));
    let (a, b, c) = tokio::join!(a.run_once(), b.run_once(), c.run_once());
    assert_eq!(
        a.unwrap().cleaned + b.unwrap().cleaned + c.unwrap().cleaned,
        12
    );
    let attempts: Vec<i32> = sqlx::query_scalar("SELECT cleanup_attempts FROM processing_jobs")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert!(attempts.iter().all(|n| *n == 1), "{attempts:?}");
    assert_eq!(app.workspaces(), 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn missing_storage_volume_is_not_reported_as_cleaned(pool: PgPool) {
    let app = TestApp::new(pool.clone(), &[]).await;
    let client = job_with_file(&app).await;
    age_job(&pool, &client, 30).await;
    let away = app.root.with_extension("lepas");
    std::fs::rename(&app.root, &away).unwrap();
    std::fs::create_dir(&app.root).unwrap();

    assert!(cleaner(&app).run_once().await.is_err());
    assert_eq!(status_of(&pool, &client).await, "expired");

    std::fs::remove_dir(&app.root).unwrap();
    std::fs::rename(&away, &app.root).unwrap();
    assert_eq!(cleaner(&app).run_once().await.unwrap().cleaned, 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn output_created_late_keeps_the_job_expiry(pool: PgPool) {
    let app = TestApp::new(pool.clone(), &[]).await;
    let client = job_with_file(&app).await;
    age_job(&pool, &client, 25).await;
    enqueue(&app, &client).await;

    let worker = processor(&app);
    let task = worker.claim().await.unwrap().unwrap();
    assert!(processor(&app).claim().await.unwrap().is_none());
    let path = app.state.storage.work_path(id_of(&client));
    let outcome = worker
        .run(&task, |_| async {
            std::fs::write(&path, PDF).unwrap();
            Ok(vec![Output {
                path: path.clone(),
                display_name: "hasil.pdf".into(),
                mime_type: PDF_MIME,
                page_count: None,
                is_archive: false,
            }])
        })
        .await
        .unwrap();
    assert_eq!(outcome, Outcome::Completed);

    let (same, files): (bool, i64) = sqlx::query_as(
        "SELECT bool_and(f.expires_at = j.expires_at), count(*)
         FROM job_files f JOIN processing_jobs j ON j.id = f.job_id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(same && files == 2);
    let detail = app.call(&client, Method::GET, "").await.json();
    assert_eq!(detail["job"]["status"], "completed");
    let output = detail["files"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["role"] == "output");
    let download = format!("/download/{}", output.unwrap()["id"].as_str().unwrap());
    assert_eq!(
        app.call(&client, Method::GET, &download).await.bytes[..],
        *PDF
    );

    // Lima menit tersisa dari job, bukan 30 menit baru untuk hasilnya.
    age_job(&pool, &client, 5).await;
    let reply = app.call(&client, Method::GET, &download).await;
    reply.assert_error(StatusCode::GONE, "JOB_EXPIRED");
    assert_eq!(cleaner(&app).run_once().await.unwrap().cleaned, 1);
    assert_eq!(app.workspaces(), 0);
    let outcome: String = sqlx::query_scalar("SELECT outcome FROM processing_jobs")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(outcome, "completed");
}

#[sqlx::test(migrations = "../../migrations")]
async fn running_process_is_stopped_before_its_files_are_removed(pool: PgPool) {
    let app = TestApp::new(pool.clone(), &[]).await;
    let client = job_with_file(&app).await;
    enqueue(&app, &client).await;
    let patient = Timing {
        lease: Duration::from_secs(60),
        grace: Duration::from_secs(30),
        ..TIMING
    };
    let worker = TaskWorker::new(app.state.pool.clone(), app.state.storage.clone(), patient);
    let task = worker.claim().await.unwrap().unwrap();

    let (started, wait_started) = oneshot::channel();
    let (checked, wait_checked) = oneshot::channel();
    let storage = app.state.storage.clone();
    let job_id = id_of(&client);
    let work = worker.run(&task, |cancel| async move {
        started.send(()).unwrap();
        // Terus menulis file baru sampai dihentikan.
        while !cancel.is_cancelled() {
            std::fs::write(storage.work_path(job_id), b"x").unwrap();
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        // Proses baru benar-benar mati setelah cleanup diperiksa, secepat apa pun mesinnya.
        wait_checked.await.unwrap();
        Err(AppError::Internal("stopped".into()))
    });
    let cleanup = async {
        wait_started.await.unwrap();
        age_job(&pool, &client, 30).await;
        // Selama lease berlaku, cleanup menutup job tetapi belum menghapus foldernya.
        let report = cleaner(&app).run_once().await.unwrap();
        assert_eq!((report.expired, report.cleaned, report.failed), (1, 0, 0));
        assert!(app.root.join(&client.id).exists());
        checked.send(()).unwrap();
    };
    let (outcome, ()) = tokio::join!(work, cleanup);
    assert_eq!(outcome.unwrap(), Outcome::Stopped);
    // Lease langsung dilepas, jadi tidak perlu menunggu habis.
    assert_eq!(cleaner(&app).run_once().await.unwrap().cleaned, 1);
    assert_eq!(app.workspaces(), 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn result_finished_after_expiry_is_never_published(pool: PgPool) {
    let app = TestApp::new(pool.clone(), &[]).await;
    let client = job_with_file(&app).await;
    enqueue(&app, &client).await;
    let slow = Timing {
        heartbeat: Duration::from_secs(60),
        ..Timing::default()
    };
    let worker = TaskWorker::new(app.state.pool.clone(), app.state.storage.clone(), slow);
    let task = worker.claim().await.unwrap().unwrap();
    let path = app.state.storage.work_path(id_of(&client));
    let outcome = worker
        .run(&task, |_| async {
            tokio::time::sleep(Duration::from_millis(100)).await;
            std::fs::write(&path, PDF).unwrap();
            // Kedaluwarsa tepat sebelum hasil didaftarkan.
            age_job(&pool, &client, 30).await;
            Ok(vec![Output {
                path: path.clone(),
                display_name: "hasil.pdf".into(),
                mime_type: PDF_MIME,
                page_count: None,
                is_archive: false,
            }])
        })
        .await
        .unwrap();
    assert_eq!(outcome, Outcome::Stopped);
    let outputs: i64 =
        sqlx::query_scalar("SELECT count(*) FROM job_files WHERE file_role = 'output'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(outputs, 0);
    assert_eq!(cleaner(&app).run_once().await.unwrap().cleaned, 1);
    assert_eq!(app.workspaces(), 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn dead_processor_releases_its_job_when_the_lease_ends(pool: PgPool) {
    let app = TestApp::new(pool.clone(), &[]).await;
    let client = job_with_file(&app).await;
    enqueue(&app, &client).await;
    processor(&app).claim().await.unwrap().unwrap();
    age_job(&pool, &client, 30).await;
    assert_eq!(cleaner(&app).run_once().await.unwrap().cleaned, 0);
    tokio::time::sleep(TIMING.lease + Duration::from_millis(100)).await;
    assert_eq!(cleaner(&app).run_once().await.unwrap().cleaned, 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn processor_stops_when_the_database_disappears(pool: PgPool) {
    let app = TestApp::new(pool.clone(), &[]).await;
    let client = job_with_file(&app).await;
    enqueue(&app, &client).await;
    let worker = processor(&app);
    let task = worker.claim().await.unwrap().unwrap();
    let started = std::time::Instant::now();
    let mut stopped_after = None;
    let result = worker
        .run(&task, |cancel| {
            let stopped_after = &mut stopped_after;
            async move {
                pool.close().await;
                cancel.cancelled().await;
                *stopped_after = Some(started.elapsed());
                Ok(vec![])
            }
        })
        .await;
    assert!(result.is_err());
    assert!(stopped_after.unwrap() < TIMING.lease);
}

#[sqlx::test(migrations = "../../migrations")]
async fn health_reports_a_missing_worker(pool: PgPool) {
    let app = TestApp::new(pool.clone(), &[("CLEANUP_INTERVAL_SECS", "1")]).await;
    let health = app.get("/api/health/cleanup").await;
    assert_eq!(health.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(health.json()["status"], "down");

    // Loop worker sungguhan: membersihkan, mencatat heartbeat, lalu berhenti saat diminta.
    let client = job_with_file(&app).await;
    age_job(&pool, &client, 30).await;
    let stop = tokio::time::sleep(Duration::from_millis(700));
    cleaner(&app).run(Duration::from_secs(1), stop).await;
    assert_eq!(app.workspaces(), 0);
    assert_eq!(app.get("/api/health/cleanup").await.status, StatusCode::OK);
}
