//! Logging terstruktur. Jangan mencatat token, password, nama file, atau isi dokumen.

use tracing_subscriber::{EnvFilter, fmt};

use crate::config::{Config, LogFormat};

pub fn init(config: &Config) -> Result<(), String> {
    let filter = EnvFilter::try_new(&config.log_filter)
        .map_err(|_| "LOG_FILTER memiliki format yang salah".to_owned())?;
    let builder = fmt().with_env_filter(filter);
    match config.log_format {
        LogFormat::Json => builder.json().try_init(),
        LogFormat::Pretty => builder.try_init(),
    }
    .map_err(|error| error.to_string())
}
