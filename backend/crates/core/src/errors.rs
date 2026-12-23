//! Error domain. Setiap varian punya kode stabil dan pesan yang aman untuk pengguna.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("resource not found")]
    NotFound,
    #[error("method not allowed")]
    MethodNotAllowed,
    #[error("invalid request")]
    InvalidRequest,
    #[error("job expired")]
    JobExpired,
    #[error("job cancelled")]
    JobCancelled,
    #[error("job does not accept changes")]
    JobLocked,
    #[error("file too large")]
    FileTooLarge { max_bytes: u64 },
    #[error("job too large")]
    JobTooLarge { max_bytes: u64 },
    #[error("too many files")]
    TooManyFiles { max: u32 },
    #[error("empty file")]
    EmptyFile,
    #[error("unsupported file type")]
    UnsupportedFile,
    #[error("file content does not match its name or type")]
    FileMismatch,
    #[error("corrupt file")]
    CorruptFile,
    #[error("upload timed out")]
    UploadTimeout,
    #[error("too many concurrent uploads")]
    Busy,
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
            Self::InvalidRequest => "INVALID_REQUEST",
            Self::JobExpired => "JOB_EXPIRED",
            Self::JobCancelled => "JOB_CANCELLED",
            Self::JobLocked => "JOB_LOCKED",
            Self::FileTooLarge { .. } => "FILE_TOO_LARGE",
            Self::JobTooLarge { .. } => "JOB_TOO_LARGE",
            Self::TooManyFiles { .. } => "TOO_MANY_FILES",
            Self::EmptyFile => "EMPTY_FILE",
            Self::UnsupportedFile => "UNSUPPORTED_FILE",
            Self::FileMismatch => "FILE_MISMATCH",
            Self::CorruptFile => "CORRUPT_FILE",
            Self::UploadTimeout => "UPLOAD_TIMEOUT",
            Self::Busy => "SERVER_BUSY",
            Self::Unavailable(_) => "SERVICE_UNAVAILABLE",
            Self::Internal(_) => "INTERNAL_ERROR",
        }
    }

    /// Pesan untuk pengguna. Detail internal hanya masuk log.
    pub fn public_message(&self) -> String {
        let megabytes = |bytes: &u64| bytes / (1024 * 1024);
        match self {
            Self::NotFound => "Halaman atau data yang diminta tidak ditemukan.".into(),
            Self::MethodNotAllowed => "Metode request ini tidak didukung.".into(),
            Self::InvalidRequest => "Permintaan tidak dapat dibaca. Muat ulang halaman.".into(),
            Self::JobExpired => {
                "Masa simpan file sudah habis. Unggah ulang untuk memulai lagi.".into()
            }
            Self::JobCancelled => "Pekerjaan ini sudah dibatalkan.".into(),
            Self::JobLocked => "Daftar file tidak dapat diubah lagi pada tahap ini.".into(),
            Self::FileTooLarge { max_bytes } => {
                format!("Ukuran file melebihi batas {} MB.", megabytes(max_bytes))
            }
            Self::JobTooLarge { max_bytes } => {
                format!(
                    "Total ukuran file melebihi batas {} MB.",
                    megabytes(max_bytes)
                )
            }
            Self::TooManyFiles { max } => format!("Tool ini menerima paling banyak {max} file."),
            Self::EmptyFile => "File ini kosong.".into(),
            Self::UnsupportedFile => "Jenis file ini tidak didukung oleh tool ini.".into(),
            Self::FileMismatch => "Isi file tidak sesuai dengan jenis atau ekstensinya.".into(),
            Self::CorruptFile => "File rusak atau strukturnya tidak dapat dibaca.".into(),
            Self::UploadTimeout => "Unggahan terlalu lama. Periksa koneksi lalu coba lagi.".into(),
            Self::Busy => "Server sedang sibuk. Coba lagi sebentar lagi.".into(),
            Self::Unavailable(_) => {
                "Layanan sedang tidak tersedia. Coba lagi sebentar lagi.".into()
            }
            Self::Internal(_) => "Terjadi kesalahan pada server. Coba lagi sebentar lagi.".into(),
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
