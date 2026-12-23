//! Error domain. Setiap varian punya kode stabil dan pesan yang aman untuk pengguna.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("resource not found")]
    NotFound,
    #[error("method not allowed")]
    MethodNotAllowed,
    #[error("service unavailable: {0}")]
    Unavailable(String),
    #[error("internal error: {0}")]
    Internal(String),
}

impl AppError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::NotFound => "NOT_FOUND",
            Self::MethodNotAllowed => "METHOD_NOT_ALLOWED",
            Self::Unavailable(_) => "SERVICE_UNAVAILABLE",
            Self::Internal(_) => "INTERNAL_ERROR",
        }
    }

    /// Pesan untuk pengguna. Detail internal hanya masuk log.
    pub fn public_message(&self) -> &'static str {
        match self {
            Self::NotFound => "Halaman atau data yang diminta tidak ditemukan.",
            Self::MethodNotAllowed => "Metode request ini tidak didukung.",
            Self::Unavailable(_) => "Layanan sedang tidak tersedia. Coba lagi sebentar lagi.",
            Self::Internal(_) => "Terjadi kesalahan pada server. Coba lagi sebentar lagi.",
        }
    }
}

impl From<sqlx::Error> for AppError {
    fn from(error: sqlx::Error) -> Self {
        match error {
            sqlx::Error::PoolTimedOut | sqlx::Error::PoolClosed | sqlx::Error::Io(_) => {
                Self::Unavailable(error.to_string())
            }
            other => Self::Internal(other.to_string()),
        }
    }
}
