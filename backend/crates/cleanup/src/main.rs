//! Worker yang menghapus file kedaluwarsa. Berjalan terpisah dari API.

use std::{error::Error, process::ExitCode};

use pdf_studio_core::{
    cleanup::worker::{self, CleanupHealth, CleanupWorker},
    config::Config,
    database,
    storage::JobStorage,
    telemetry, workers,
};

#[tokio::main]
async fn main() -> ExitCode {
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("PDF Studio cleanup: {error}");
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<(), Box<dyn Error>> {
    match dotenvy::dotenv() {
        Ok(_) => {}
        Err(error) if error.not_found() => {}
        // Error dotenvy memuat isi baris yang salah, jadi tidak ditampilkan.
        Err(_) => return Err("file .env tidak dapat dibaca; periksa formatnya".into()),
    }
    let config = Config::from_env()?;
    let pool = database::create_pool(&config)?;

    match std::env::args().nth(1).as_deref() {
        // Dipakai health check container; hanya kondisi Up yang dianggap sehat.
        Some("healthcheck") => {
            return match worker::health(&pool, config.cleanup_interval).await? {
                CleanupHealth::Up => Ok(()),
                other => Err(format!("status {other:?}").into()),
            };
        }
        Some(other) => return Err(format!("perintah tidak dikenal: {other}").into()),
        None => {}
    }

    telemetry::init(&config)?;
    tracing::info!(
        interval_secs = config.cleanup_interval.as_secs(),
        "cleanup worker started"
    );
    // Storage atau database yang belum siap tidak menghentikan worker; putaran berikutnya mencoba lagi.
    CleanupWorker::new(pool.clone(), JobStorage::new(config.storage_root))
        .run(config.cleanup_interval, workers::shutdown_signal())
        .await;
    pool.close().await;
    Ok(())
}
