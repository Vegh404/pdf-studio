use std::{error::Error, net::SocketAddr, process::ExitCode};

use pdf_studio_api::{AppState, build_router};
use pdf_studio_core::{
    config::Config, database, errors::AppError, repositories::admin::AdminRole, services,
    telemetry, workers,
};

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
        Some("create-admin") => {
            let name = std::env::args()
                .nth(2)
                .ok_or("tulis nama akunnya: create-admin <nama> [--viewer]")?;
            let role = match std::env::args().nth(3).as_deref() {
                None => AdminRole::Admin,
                Some("--viewer") => AdminRole::Viewer,
                Some(_) => return Err("pilihan yang dikenal hanya --viewer".into()),
            };
            let password = services::admin::create_account(&pool, &name, role)
                .await
                .map_err(|error| match error {
                    AppError::InvalidOptions(message) => message.to_owned(),
                    other => other.to_string(),
                })?;
            println!("Akun    : {name}");
            println!("Password: {}", password.expose());
            println!("Simpan sekarang; password ini tidak bisa ditampilkan lagi.");
            return Ok(());
        }
        Some(other) => return Err(format!("perintah tidak dikenal: {other}").into()),
        None => {}
    }

    if config.run_migrations {
        database::migrate(&pool).await?;
        tracing::info!("migrations applied");
    }
    let address = SocketAddr::new(config.host, config.port);
    let state = AppState::new(pool.clone(), config);
    state.storage.prepare().await?;
    let router = build_router(state)?;
    let listener = tokio::net::TcpListener::bind(address).await?;
    tracing::info!(%address, "API listening");
    let service = router.into_make_service_with_connect_info::<SocketAddr>();
    axum::serve(listener, service)
        .with_graceful_shutdown(workers::shutdown_signal())
        .await?;
    pool.close().await;
    Ok(())
}
