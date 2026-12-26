//! Error domain. Setiap varian punya kode stabil dan pesan yang aman untuk pengguna.

use serde::{Deserialize, Serialize};
use thiserror::Error;
use utoipa::ToSchema;

/// Angka di dalam pesan, supaya klien bisa menyusun pesannya sendiri dalam bahasa lain.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct ErrorParams {
    /// Urutan file yang bermasalah, dimulai dari 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<usize>,
    /// Batas yang dilanggar: byte untuk ukuran, selain itu jumlah file atau halaman.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u64>,
}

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
    #[error("invalid options: {0}")]
    InvalidOptions(&'static str),
    #[error("not enough files")]
    NotEnoughFiles { min: u32 },
    #[error("document is password protected")]
    PasswordProtected,
    #[error("document is not encrypted")]
    NotEncrypted,
    #[error("wrong document password")]
    WrongDocumentPassword,
    #[error("new document password has the wrong form")]
    InvalidDocumentPassword,
    #[error("nothing in the document can be recovered")]
    BeyondRepair,
    #[error("too many pages")]
    TooManyPages { max: u32 },
    #[error("page out of range")]
    PageOutOfRange { pages: u32 },
    #[error("too many output files")]
    TooManyOutputs { max: u32 },
    #[error("output too large")]
    OutputTooLarge,
    #[error("result is not smaller than the input")]
    NotSmaller,
    #[error("document has no text to rebuild")]
    NeedsOcr,
    #[error("no tables found")]
    NoTables,
    #[error("every page already has text")]
    AlreadyHasText,
    #[error("no text was recognized")]
    NoTextFound,
    #[error("OCR language is not installed")]
    LanguageUnavailable,
    #[error("text uses characters the fonts do not have")]
    UnsupportedText,
    #[error("image too large")]
    ImageTooLarge,
    #[error("processing timed out")]
    ProcessingTimeout,
    #[error("processing used too much memory")]
    TooComplex,
    #[error("processing failed: {0}")]
    ProcessingFailed(String),
    /// Masalah pada salah satu dari beberapa file; `position` dimulai dari 1.
    #[error("input {position}: {source}")]
    InFile {
        position: usize,
        source: Box<AppError>,
    },
    #[error("upload timed out")]
    UploadTimeout,
    #[error("too many concurrent uploads")]
    Busy,
    #[error("too many requests from one client")]
    RateLimited { retry_after: u64 },
    #[error("too many unfinished jobs from one client")]
    TooManyActive { max: u32 },
    #[error("not enough free disk space")]
    StorageFull,
    #[error("service unavailable: {0}")]
    Unavailable(String),
    #[error("wrong username or password")]
    InvalidLogin,
    #[error("not signed in")]
    NotSignedIn,
    #[error("not allowed for this role")]
    Forbidden,
    #[error("too many login attempts")]
    TooManyAttempts,
    #[error("current password is wrong")]
    WrongPassword,
    #[error("new password has the wrong length")]
    WeakPassword,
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
            Self::InvalidOptions(_) => "INVALID_OPTIONS",
            Self::NotEnoughFiles { .. } => "NOT_ENOUGH_FILES",
            Self::PasswordProtected => "PASSWORD_PROTECTED",
            Self::NotEncrypted => "NOT_ENCRYPTED",
            Self::WrongDocumentPassword => "WRONG_DOCUMENT_PASSWORD",
            Self::InvalidDocumentPassword => "INVALID_DOCUMENT_PASSWORD",
            Self::BeyondRepair => "BEYOND_REPAIR",
            Self::TooManyPages { .. } => "TOO_MANY_PAGES",
            Self::PageOutOfRange { .. } => "PAGE_OUT_OF_RANGE",
            Self::TooManyOutputs { .. } => "TOO_MANY_OUTPUTS",
            Self::OutputTooLarge => "OUTPUT_TOO_LARGE",
            Self::NotSmaller => "NOT_SMALLER",
            Self::NeedsOcr => "NEEDS_OCR",
            Self::NoTables => "NO_TABLES",
            Self::AlreadyHasText => "ALREADY_HAS_TEXT",
            Self::NoTextFound => "NO_TEXT_FOUND",
            Self::LanguageUnavailable => "LANGUAGE_UNAVAILABLE",
            Self::UnsupportedText => "UNSUPPORTED_TEXT",
            Self::ImageTooLarge => "IMAGE_TOO_LARGE",
            Self::ProcessingTimeout => "PROCESSING_TIMEOUT",
            Self::TooComplex => "TOO_COMPLEX",
            Self::ProcessingFailed(_) => "PROCESSING_FAILED",
            Self::InFile { source, .. } => source.code(),
            Self::UploadTimeout => "UPLOAD_TIMEOUT",
            Self::Busy => "SERVER_BUSY",
            Self::RateLimited { .. } => "RATE_LIMITED",
            Self::TooManyActive { .. } => "TOO_MANY_ACTIVE",
            Self::StorageFull => "STORAGE_FULL",
            Self::Unavailable(_) => "SERVICE_UNAVAILABLE",
            Self::InvalidLogin => "INVALID_LOGIN",
            Self::NotSignedIn => "NOT_SIGNED_IN",
            Self::Forbidden => "FORBIDDEN",
            Self::TooManyAttempts => "TOO_MANY_ATTEMPTS",
            Self::WrongPassword => "WRONG_PASSWORD",
            Self::WeakPassword => "WEAK_PASSWORD",
            Self::Internal(_) => "INTERNAL_ERROR",
        }
    }

    /// `None` jika pesannya tidak memuat angka.
    pub fn params(&self) -> Option<ErrorParams> {
        let limit = match self {
            Self::InFile { position, source } => {
                return Some(ErrorParams {
                    file: Some(*position),
                    ..source.params().unwrap_or_default()
                });
            }
            Self::FileTooLarge { max_bytes } | Self::JobTooLarge { max_bytes } => *max_bytes,
            Self::TooManyActive { max }
            | Self::TooManyFiles { max }
            | Self::TooManyPages { max }
            | Self::TooManyOutputs { max } => u64::from(*max),
            Self::NotEnoughFiles { min } => u64::from(*min),
            Self::PageOutOfRange { pages } => u64::from(*pages),
            _ => return None,
        };
        Some(ErrorParams {
            file: None,
            limit: Some(limit),
        })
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
            Self::JobLocked => "Dokumen sedang diproses. Tunggu sampai selesai.".into(),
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
            Self::InvalidOptions(message) => (*message).into(),
            Self::NotEnoughFiles { min } => format!("Unggah minimal {min} file dulu."),
            Self::PasswordProtected => {
                "File ini terkunci password atau dibatasi pemiliknya. Buka kuncinya dulu, lalu \
                 unggah lagi."
                    .into()
            }
            Self::NotEncrypted => "PDF ini tidak dikunci, jadi bisa langsung dipakai.".into(),
            Self::WrongDocumentPassword => "Password-nya salah. Periksa lagi lalu coba ulang.".into(),
            Self::InvalidDocumentPassword => {
                "Password harus minimal 4 karakter dan tidak terlalu panjang.".into()
            }
            Self::BeyondRepair => {
                "Isi PDF ini tidak bisa diselamatkan. Coba unduh ulang atau minta salinan baru dari \
                 pengirimnya."
                    .into()
            }
            Self::TooManyPages { max } => {
                format!("Jumlah halaman melebihi batas {max} halaman per proses.")
            }
            Self::PageOutOfRange { pages } => {
                format!("Dokumen ini hanya punya {pages} halaman. Periksa lagi rentangnya.")
            }
            Self::TooManyOutputs { max } => {
                format!("Pembagian ini menghasilkan lebih dari {max} file. Perbesar kelompoknya.")
            }
            Self::OutputTooLarge => "Ukuran hasil melebihi batas server.".into(),
            Self::NotSmaller => {
                "File ini tidak bisa diperkecil lagi dengan preset ini. File asli tidak berubah."
                    .into()
            }
            Self::NeedsOcr => {
                "Dokumen ini berisi gambar hasil scan tanpa teks, jadi belum bisa diubah menjadi \
                 dokumen editable. Teksnya harus dikenali dulu dengan OCR."
                    .into()
            }
            Self::NoTables => {
                "Tidak ada tabel yang terdeteksi di dokumen ini, jadi tidak ada yang bisa \
                 dipindahkan ke Excel."
                    .into()
            }
            Self::AlreadyHasText => {
                "Semua halaman dokumen ini sudah memiliki teks yang bisa dicari, jadi OCR tidak \
                 diperlukan."
                    .into()
            }
            Self::NoTextFound => {
                "Tidak ada teks yang bisa dikenali di dokumen ini. Halamannya mungkin kosong atau \
                 kualitas scan-nya terlalu rendah."
                    .into()
            }
            Self::LanguageUnavailable => "Bahasa OCR yang dipilih tidak terpasang.".into(),
            Self::UnsupportedText => {
                "Ada karakter yang belum didukung editor, misalnya emoji atau aksara Arab dan \
                 Mandarin."
                    .into()
            }
            Self::ImageTooLarge => {
                "Ukuran gambar terlalu besar untuk diolah. Pakai resolusi yang lebih rendah.".into()
            }
            Self::ProcessingTimeout => {
                "Dokumen ini terlalu lama diproses. Coba dengan file yang lebih kecil.".into()
            }
            Self::TooComplex => {
                "Dokumen ini butuh memori lebih besar dari yang diizinkan. Coba bagi menjadi \
                 beberapa bagian."
                    .into()
            }
            Self::ProcessingFailed(_) => "Dokumen ini tidak berhasil diproses.".into(),
            Self::InFile { position, source } => {
                format!("File ke-{position}: {}", source.public_message())
            }
            Self::UploadTimeout => "Unggahan terlalu lama. Periksa koneksi lalu coba lagi.".into(),
            Self::RateLimited { .. } => {
                "Terlalu banyak permintaan dalam waktu singkat. Tunggu sebentar lalu coba lagi."
                    .into()
            }
            Self::TooManyActive { max } => {
                format!(
                    "Masih ada {max} dokumen yang sedang diproses. Tunggu salah satunya selesai."
                )
            }
            Self::StorageFull => {
                "Penyimpanan server sedang penuh. Coba lagi beberapa menit lagi.".into()
            }
            Self::Busy => "Server sedang sibuk. Coba lagi sebentar lagi.".into(),
            Self::Unavailable(_) => {
                "Layanan sedang tidak tersedia. Coba lagi sebentar lagi.".into()
            }
            Self::InvalidLogin => "Nama akun atau password salah.".into(),
            Self::NotSignedIn => "Sesi sudah berakhir. Masuk lagi untuk melanjutkan.".into(),
            Self::Forbidden => "Akun ini hanya boleh melihat, tidak boleh mengubah.".into(),
            Self::TooManyAttempts => {
                "Terlalu banyak percobaan masuk. Tunggu lima menit lalu coba lagi.".into()
            }
            Self::WrongPassword => "Password yang sekarang salah.".into(),
            Self::WeakPassword => "Password baru harus 12 sampai 200 karakter.".into(),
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
