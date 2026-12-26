//! Konfigurasi dari environment, divalidasi seluruhnya saat startup.

use std::{fmt::Display, net::IpAddr, path::PathBuf, str::FromStr, time::Duration};

use thiserror::Error;

use crate::{auth::Secret, cleanup::Retention, network::AddressRange};

const MB: u64 = 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppEnv {
    Development,
    Production,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogFormat {
    Pretty,
    Json,
}

/// Cloudflare Workers AI, untuk pertanyaan yang belum punya jawaban siap pakai.
#[derive(Debug, Clone)]
pub struct AssistantConfig {
    pub api_url: String,
    pub account_id: String,
    pub token: Secret,
    pub model: String,
    /// Pertanyaan per hari dari semua pengunjung.
    pub daily_limit: u32,
}

#[derive(Debug, Clone)]
pub struct Config {
    pub env: AppEnv,
    pub host: IpAddr,
    pub port: u16,
    pub database_url: Secret,
    pub database_max_connections: u32,
    pub database_acquire_timeout: Duration,
    pub run_migrations: bool,
    pub storage_root: PathBuf,
    pub max_upload_bytes: u64,
    pub max_files_per_job: u32,
    pub max_job_bytes: u64,
    pub upload_timeout: Duration,
    pub max_concurrent_uploads: usize,
    /// Unggahan dan proses ditolak jika sisa disk lebih kecil dari ini.
    pub min_free_disk_bytes: u64,
    /// Batas request satu pengunjung.
    pub requests_per_minute: u32,
    /// Total unggahan satu pengunjung per 30 menit.
    pub upload_quota_bytes: u64,
    pub max_active_jobs_per_client: u32,
    pub max_queued_jobs: u32,
    /// Proxy yang `X-Forwarded-For`-nya dipercaya.
    pub trusted_proxies: Vec<AddressRange>,
    pub cleanup_interval: Duration,
    pub qpdf_path: PathBuf,
    /// Program utama LibreOffice.
    pub soffice_path: PathBuf,
    /// Pustaka dinamis PDFium.
    pub pdfium_path: PathBuf,
    pub tesseract_path: PathBuf,
    /// Folder berisi file `*.traineddata` dan `pdf.ttf`.
    pub tessdata_path: PathBuf,
    pub ocr_max_pages: u32,
    pub ocr_timeout: Duration,
    /// Halaman yang dikenali bersamaan untuk satu dokumen.
    pub ocr_parallel_pages: usize,
    pub worker_concurrency: usize,
    pub process_timeout: Duration,
    /// Batas memori satu proses engine.
    pub engine_memory_bytes: u64,
    pub max_pages_per_job: u32,
    pub retention: Retention,
    /// Menentukan pergantian hari di statistik.
    pub utc_offset_hours: i32,
    pub cors_allowed_origins: Vec<String>,
    /// Kosong jika asisten tidak dinyalakan.
    pub assistant: Option<AssistantConfig>,
    pub log_format: LogFormat,
    pub log_filter: String,
}

/// Semua masalah dilaporkan sekaligus. Pesan tidak memuat nilai variabel,
/// karena nilainya bisa berisi password.
#[derive(Debug, Error, PartialEq, Eq)]
#[error("konfigurasi tidak valid:\n  - {}", .0.join("\n  - "))]
pub struct ConfigError(pub Vec<String>);

struct Reader<F> {
    lookup: F,
    problems: Vec<String>,
}

impl<F: Fn(&str) -> Option<String>> Reader<F> {
    fn raw(&self, key: &str) -> Option<String> {
        (self.lookup)(key)
            .map(|v| v.trim().to_owned())
            .filter(|v| !v.is_empty())
    }

    fn required(&mut self, key: &str) -> String {
        self.raw(key).unwrap_or_else(|| {
            self.problems.push(format!("{key} wajib diisi"));
            String::new()
        })
    }

    fn parse<T: FromStr>(&mut self, key: &str, default: T) -> T {
        match self.raw(key).map(|v| v.parse::<T>()) {
            None => default,
            Some(Ok(value)) => value,
            Some(Err(_)) => {
                self.problems
                    .push(format!("{key} memiliki format yang salah"));
                default
            }
        }
    }

    fn in_range<T>(&mut self, key: &str, default: T, min: T, max: T) -> T
    where
        T: FromStr + PartialOrd + Display + Copy,
    {
        let value = self.parse(key, default);
        if value < min || value > max {
            self.problems
                .push(format!("{key} harus antara {min} dan {max}"));
            return default;
        }
        value
    }

    fn choice<T: Copy>(&mut self, key: &str, default: T, options: &[(&str, T)]) -> T {
        let Some(value) = self.raw(key) else {
            return default;
        };
        if let Some((_, found)) = options.iter().find(|(name, _)| *name == value) {
            return *found;
        }
        let names: Vec<_> = options.iter().map(|(name, _)| *name).collect();
        self.problems
            .push(format!("{key} harus salah satu dari: {}", names.join(", ")));
        default
    }

    fn assistant(&mut self, env: AppEnv) -> Option<AssistantConfig> {
        let daily_limit = self.in_range("ASSISTANT_DAILY_LIMIT", 150, 1, 100_000);
        let account_id = self.raw("CLOUDFLARE_ACCOUNT_ID");
        let token = self.raw("CLOUDFLARE_API_TOKEN");
        let api_url = self
            .raw("CLOUDFLARE_API_URL")
            .unwrap_or_else(|| "https://api.cloudflare.com/client/v4".into());
        // Token tidak boleh terkirim tanpa enkripsi; http:// hanya untuk server tiruan di test.
        if !api_url.starts_with("https://") && env == AppEnv::Production {
            self.problems
                .push("CLOUDFLARE_API_URL harus berupa URL https://".into());
        }
        let (account_id, token) = match (account_id, token) {
            (None, None) => return None,
            (Some(account_id), Some(token)) => (account_id, token),
            _ => {
                self.problems.push(
                    "CLOUDFLARE_ACCOUNT_ID dan CLOUDFLARE_API_TOKEN harus diisi keduanya".into(),
                );
                return None;
            }
        };
        if account_id.len() != 32 || !account_id.bytes().all(|b| b.is_ascii_hexdigit()) {
            self.problems
                .push("CLOUDFLARE_ACCOUNT_ID harus 32 karakter heksadesimal".into());
        }
        if !token.bytes().all(|b| b.is_ascii_graphic()) {
            self.problems
                .push("CLOUDFLARE_API_TOKEN memiliki format yang salah".into());
        }
        Some(AssistantConfig {
            api_url,
            account_id,
            token: Secret::new(token),
            model: self
                .raw("CLOUDFLARE_MODEL")
                .unwrap_or_else(|| "@cf/aisingapore/gemma-sea-lion-v4-27b-it".into()),
            daily_limit,
        })
    }
}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(|key| std::env::var(key).ok())
    }

    pub fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let mut r = Reader {
            lookup,
            problems: Vec::new(),
        };

        let env = r.choice(
            "APP_ENV",
            AppEnv::Production,
            &[
                ("development", AppEnv::Development),
                ("production", AppEnv::Production),
            ],
        );

        let database_url = r.required("DATABASE_URL");
        if !database_url.is_empty()
            && !["postgres://", "postgresql://"]
                .iter()
                .any(|p| database_url.starts_with(p))
        {
            r.problems
                .push("DATABASE_URL harus berupa URL postgres://".into());
        }

        let storage_root = PathBuf::from(r.required("STORAGE_ROOT"));
        if !storage_root.as_os_str().is_empty()
            && (!storage_root.is_absolute() || storage_root.parent().is_none())
        {
            r.problems
                .push("STORAGE_ROOT harus path absolut dan bukan root filesystem".into());
        }

        let retention_minutes = r.in_range(
            "RETENTION_MINUTES",
            crate::cleanup::MAX_RETENTION_MINUTES,
            crate::cleanup::MIN_RETENTION_MINUTES,
            crate::cleanup::MAX_RETENTION_MINUTES,
        );
        let retention = Retention::from_minutes(retention_minutes);

        let cors_allowed_origins: Vec<String> = r
            .raw("CORS_ALLOWED_ORIGINS")
            .unwrap_or_default()
            .split(',')
            .map(|origin| origin.trim().to_owned())
            .filter(|origin| !origin.is_empty())
            .collect();
        for origin in &cors_allowed_origins {
            let https = origin.starts_with("https://");
            let dev_http = env == AppEnv::Development && origin.starts_with("http://");
            if !(https || dev_http) || origin.ends_with('/') || origin.contains('*') {
                r.problems.push(
                    "CORS_ALLOWED_ORIGINS harus berisi origin https:// tanpa wildcard atau garis \
                     miring penutup (http:// hanya untuk development)"
                        .into(),
                );
                break;
            }
        }

        let mut trusted_proxies = Vec::new();
        let proxies = r.raw("TRUSTED_PROXIES");
        for proxy in proxies.as_deref().unwrap_or("127.0.0.1,::1").split(',') {
            match proxy.trim().parse() {
                Ok(range) => trusted_proxies.push(range),
                Err(()) => {
                    r.problems.push(
                        "TRUSTED_PROXIES harus berisi alamat IP atau rentang seperti 172.16.0.0/12"
                            .into(),
                    );
                    break;
                }
            }
        }

        let assistant = r.assistant(env);
        let max_upload_mb: u64 = r.in_range("MAX_UPLOAD_MB", 50, 1, 1024);
        let max_job_mb: u64 = r.in_range("MAX_JOB_MB", 200, 1, 10_240);
        if max_job_mb < max_upload_mb {
            r.problems
                .push("MAX_JOB_MB tidak boleh lebih kecil dari MAX_UPLOAD_MB".into());
        }
        let upload_quota_mb: u64 = r.in_range("UPLOAD_QUOTA_MB", 1000, 1, 1_048_576);
        if upload_quota_mb < max_job_mb {
            r.problems
                .push("UPLOAD_QUOTA_MB tidak boleh lebih kecil dari MAX_JOB_MB".into());
        }
        let config = Self {
            env,
            host: r.parse("API_HOST", IpAddr::from([127, 0, 0, 1])),
            port: r.in_range("API_PORT", 8080, 1, u16::MAX),
            database_url: Secret::new(database_url),
            database_max_connections: r.in_range("DATABASE_MAX_CONNECTIONS", 10, 1, 200),
            database_acquire_timeout: Duration::from_secs(r.in_range(
                "DATABASE_ACQUIRE_TIMEOUT_SECS",
                5,
                1,
                60,
            )),
            run_migrations: r.parse("RUN_MIGRATIONS", false),
            storage_root,
            max_upload_bytes: max_upload_mb * MB,
            max_files_per_job: r.in_range("MAX_FILES_PER_JOB", 20, 1, 100),
            max_job_bytes: max_job_mb * MB,
            upload_timeout: Duration::from_secs(r.in_range("UPLOAD_TIMEOUT_SECS", 300, 1, 1500)),
            max_concurrent_uploads: r.in_range("MAX_CONCURRENT_UPLOADS", 8, 1, 256),
            min_free_disk_bytes: r.in_range("MIN_FREE_DISK_MB", 2048, 0, 1_048_576) * MB,
            requests_per_minute: r.in_range("REQUESTS_PER_MINUTE", 300, 10, 100_000),
            upload_quota_bytes: upload_quota_mb * MB,
            max_active_jobs_per_client: r.in_range("MAX_ACTIVE_JOBS_PER_CLIENT", 3, 1, 1000),
            max_queued_jobs: r.in_range("MAX_QUEUED_JOBS", 200, 1, 100_000),
            trusted_proxies,
            cleanup_interval: Duration::from_secs(r.in_range("CLEANUP_INTERVAL_SECS", 60, 1, 300)),
            qpdf_path: PathBuf::from(r.raw("QPDF_PATH").unwrap_or_else(|| "qpdf".into())),
            soffice_path: PathBuf::from(
                r.raw("SOFFICE_PATH")
                    .unwrap_or_else(|| "/usr/lib/libreoffice/program/soffice.bin".into()),
            ),
            pdfium_path: PathBuf::from(
                r.raw("PDFIUM_PATH")
                    .unwrap_or_else(|| "/opt/pdfium/lib/libpdfium.so".into()),
            ),
            tesseract_path: PathBuf::from(
                r.raw("TESSERACT_PATH")
                    .unwrap_or_else(|| "/usr/bin/tesseract".into()),
            ),
            tessdata_path: PathBuf::from(
                r.raw("TESSDATA_PATH")
                    .unwrap_or_else(|| "/usr/share/tesseract-ocr/5/tessdata".into()),
            ),
            ocr_max_pages: r.in_range("OCR_MAX_PAGES", 100, 1, 1000),
            ocr_timeout: Duration::from_secs(r.in_range("OCR_TIMEOUT_SECS", 600, 5, 1500)),
            ocr_parallel_pages: r.in_range("OCR_PARALLEL_PAGES", 2, 1, 16),
            worker_concurrency: r.in_range("WORKER_CONCURRENCY", 2, 1, 32),
            process_timeout: Duration::from_secs(r.in_range("PROCESS_TIMEOUT_SECS", 120, 5, 900)),
            engine_memory_bytes: r.in_range("ENGINE_MEMORY_MB", 1024, 64, 65_536) * MB,
            max_pages_per_job: r.in_range("MAX_PAGES_PER_JOB", 2000, 1, 20_000),
            retention: match retention {
                Some(value) => value,
                None => return Err(ConfigError(r.problems)),
            },
            utc_offset_hours: r.in_range("UTC_OFFSET_HOURS", 7, -12, 14),
            cors_allowed_origins,
            assistant,
            log_format: r.choice(
                "LOG_FORMAT",
                LogFormat::Json,
                &[("pretty", LogFormat::Pretty), ("json", LogFormat::Json)],
            ),
            log_filter: r.raw("LOG_FILTER").unwrap_or_else(|| "info".into()),
        };

        if r.problems.is_empty() {
            Ok(config)
        } else {
            Err(ConfigError(r.problems))
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    fn load(overrides: &[(&str, &str)]) -> Result<Config, ConfigError> {
        let root = if cfg!(windows) {
            "C:/data/jobs"
        } else {
            "/data/jobs"
        };
        let mut vars = HashMap::from([
            ("DATABASE_URL", "postgres://user:s3cret@localhost/db"),
            ("STORAGE_ROOT", root),
        ]);
        vars.extend(overrides.iter().copied());
        Config::from_lookup(|key| vars.get(key).map(|v| (*v).to_owned()))
    }

    #[test]
    fn defaults_match_product_rules() {
        let config = load(&[]).unwrap();
        assert_eq!(config.env, AppEnv::Production);
        assert_eq!(config.max_upload_bytes, 50 * 1024 * 1024);
        assert_eq!(config.retention.minutes(), 30);
        assert!(!config.run_migrations);
    }

    #[test]
    fn reports_every_problem_without_leaking_values() {
        let error = load(&[
            ("DATABASE_URL", "mysql://user:s3cret@localhost/db"),
            ("STORAGE_ROOT", "relative/path"),
            ("API_PORT", "abc"),
            ("LOG_FORMAT", "xml"),
        ])
        .unwrap_err();
        assert_eq!(error.0.len(), 4);
        assert!(!error.to_string().contains("s3cret"));
    }

    #[test]
    fn retention_above_thirty_minutes_is_rejected() {
        assert!(load(&[("RETENTION_MINUTES", "31")]).is_err());
        assert_eq!(
            load(&[("RETENTION_MINUTES", "10")])
                .unwrap()
                .retention
                .minutes(),
            10
        );
    }

    #[test]
    fn cors_requires_https_in_production() {
        assert!(load(&[("CORS_ALLOWED_ORIGINS", "http://example.com")]).is_err());
        assert!(load(&[("CORS_ALLOWED_ORIGINS", "*")]).is_err());
        assert!(load(&[("CORS_ALLOWED_ORIGINS", "https://a.id, https://b.id")]).is_ok());
        assert!(
            load(&[
                ("APP_ENV", "development"),
                ("CORS_ALLOWED_ORIGINS", "http://localhost:5173")
            ])
            .is_ok()
        );
    }

    #[test]
    fn limits_and_proxies_are_validated() {
        let config = load(&[("TRUSTED_PROXIES", "10.0.0.0/8, ::1")]).unwrap();
        assert_eq!(config.trusted_proxies.len(), 2);
        assert!(load(&[("TRUSTED_PROXIES", "nginx")]).is_err());
        assert!(load(&[("UPLOAD_QUOTA_MB", "199")]).is_err());
        assert!(load(&[("ENGINE_MEMORY_MB", "8")]).is_err());
    }

    #[test]
    fn assistant_needs_both_credentials() {
        const ACCOUNT: (&str, &str) = ("CLOUDFLARE_ACCOUNT_ID", "0123456789abcdef0123456789abcdef");
        const TOKEN: (&str, &str) = ("CLOUDFLARE_API_TOKEN", "k3y");
        assert!(load(&[]).unwrap().assistant.is_none());
        assert!(load(&[ACCOUNT]).is_err());
        assert!(load(&[TOKEN]).is_err());
        assert!(load(&[("CLOUDFLARE_ACCOUNT_ID", "../x"), TOKEN]).is_err());
        assert!(load(&[ACCOUNT, TOKEN, ("CLOUDFLARE_API_URL", "http://a.id")]).is_err());
        let config = load(&[ACCOUNT, TOKEN]).unwrap();
        assert!(!format!("{config:?}").contains("k3y"));
        assert_eq!(config.assistant.unwrap().daily_limit, 150);
    }

    #[test]
    fn debug_output_hides_database_password() {
        assert!(!format!("{:?}", load(&[]).unwrap()).contains("s3cret"));
    }
}
