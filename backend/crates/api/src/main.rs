use std::{error::Error, net::SocketAddr, process::ExitCode, sync::Arc};

use pdf_studio_api::{AppState, build_router};
use pdf_studio_core::{config::Config, database, storage, telemetry, workers};

#[tokio::main]
async fn main() -> ExitCode {
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            // Logger mungkin belum aktif ketika konfigurasi gagal dibaca.
            eprintln!("PDF Studio API gagal dijalankan: {error}");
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
    telemetry::init(&config)?;

    let pool = database::create_pool(&config)?;
    match std::env::args().nth(1).as_deref() {
        Some("migrate") => {
            database::migrate(&pool).await?;
            tracing::info!("migrations applied");
            return Ok(());
        }
        Some(other) => return Err(format!("perintah tidak dikenal: {other}").into()),
        None => {}
    }

    if config.run_migrations {
        database::migrate(&pool).await?;
        tracing::info!("migrations applied");
    }
    storage::prepare_root(&config.storage_root).await?;

    let address = SocketAddr::new(config.host, config.port);
    let router = build_router(AppState {
        pool: pool.clone(),
        config: Arc::new(config),
    })?;
    let listener = tokio::net::TcpListener::bind(address).await?;
    tracing::info!(%address, "API listening");
    axum::serve(listener, router)
        .with_graceful_shutdown(workers::shutdown_signal())
        .await?;
    pool.close().await;
    Ok(())
}
