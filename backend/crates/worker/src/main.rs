//! Worker pemroses dokumen. Berjalan terpisah dari API.

use std::{error::Error, path::Path, process::ExitCode, time::Duration};

use pdf_studio_core::{config::Config, database, storage::JobStorage, telemetry, workers};
use pdf_studio_worker::{
    Processor,
    engine::{Engine, images},
};
use tokio_util::sync::CancellationToken;

/// Kesempatan menuntaskan dokumen yang sedang diproses saat worker diminta berhenti.
const SHUTDOWN_GRACE: Duration = Duration::from_secs(20);

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().collect();
    // Proses anak: satu dokumen, tanpa akses konfigurasi maupun database.
    if args.get(1).is_some_and(|arg| arg == images::COMMAND) {
        return match images::run_command(&args[2..]) {
            Ok(()) => ExitCode::SUCCESS,
            Err(_) => ExitCode::FAILURE,
        };
    }
    let command = args.get(1).and_then(|arg| arg.to_str()).map(str::to_owned);
    let runtime = match tokio::runtime::Runtime::new() {
        Ok(runtime) => runtime,
        Err(error) => {
            eprintln!("PDF Studio worker: {error}");
            return ExitCode::FAILURE;
        }
    };
    match runtime.block_on(run(command.as_deref())) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("PDF Studio worker: {error}");
            ExitCode::FAILURE
        }
    }
}

async fn run(command: Option<&str>) -> Result<(), Box<dyn Error>> {
    match dotenvy::dotenv() {
        Ok(_) => {}
        Err(error) if error.not_found() => {}
        // Error dotenvy memuat isi baris yang salah, jadi tidak ditampilkan.
        Err(_) => return Err("file .env tidak dapat dibaca; periksa formatnya".into()),
    }
    let config = Config::from_env()?;
    let pool = database::create_pool(&config)?;
    match command {
        // Dipakai health check container.
        Some("healthcheck") => {
            let within = Duration::from_secs(60);
            let kind = workers::PROCESSING_WORKER;
            return if pdf_studio_core::repositories::worker_alive(&pool, kind, within).await? {
                Ok(())
            } else {
                Err("tidak ada worker yang aktif".into())
            };
        }
        Some(other) => return Err(format!("perintah tidak dikenal: {other}").into()),
        None => {}
    }

    telemetry::init(&config)?;
    let engine = Engine::new(&config.qpdf_path, Path::new(&std::env::current_exe()?));
    let version = engine
        .qpdf_version()
        .await
        .map_err(|_| "qpdf tidak dapat dijalankan; periksa QPDF_PATH")?;
    tracing::info!(
        qpdf = version,
        concurrency = config.worker_concurrency,
        "processing worker started"
    );

    let stop = CancellationToken::new();
    let mut slots = tokio::task::JoinSet::new();
    for _ in 0..config.worker_concurrency {
        let storage = JobStorage::new(config.storage_root.clone());
        let processor = Processor::new(pool.clone(), storage, engine.clone(), &config);
        let stop = stop.clone();
        slots.spawn(async move { processor.run(stop).await });
    }
    workers::shutdown_signal().await;
    stop.cancel();
    let finished = async { while slots.join_next().await.is_some() {} };
    if tokio::time::timeout(SHUTDOWN_GRACE, finished)
        .await
        .is_err()
    {
        // Proses anak ikut mati; task diambil ulang worker lain setelah lease-nya habis.
        tracing::warn!("unfinished work left for another worker");
        slots.shutdown().await;
    }
    pool.close().await;
    Ok(())
}
