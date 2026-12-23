//! Login, sesi, dan pengaturan admin.

use std::{
    collections::HashMap,
    net::IpAddr,
    sync::Mutex,
    time::{Duration, Instant},
};

use serde_json::json;
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use tokio::sync::Semaphore;

use crate::{
    auth::{JobToken, Secret},
    cleanup::Retention,
    config::Config,
    errors::AppError,
    password,
    repositories::admin::{self as repo, AdminRole, Session},
};

pub const SESSION_HOURS: i32 = 8;
/// Per alamat, supaya orang lain tidak bisa mengunci akun admin hanya dengan tahu namanya.
const MAX_ATTEMPTS: u32 = 10;
/// Batas gabungan semua alamat, untuk tebakan yang disebar ke banyak komputer.
const MAX_ATTEMPTS_PER_NAME: u32 = 200;
const ATTEMPT_WINDOW: Duration = Duration::from_secs(300);
/// Setiap hitungan Argon2 memakai sekitar 19 MB memori.
const PARALLEL_CHECKS: usize = 2;

/// Membatasi percobaan password per alamat dan nama akun, sama untuk akun yang ada maupun tidak.
/// Kuncinya potongan hash, jadi ukurannya terbatas walaupun nama yang dicoba tidak terbatas.
pub struct LoginGuard {
    attempts: Mutex<HashMap<[u8; 2], (Instant, u32)>>,
    checks: Semaphore,
}

impl Default for LoginGuard {
    fn default() -> Self {
        Self {
            attempts: Mutex::default(),
            checks: Semaphore::new(PARALLEL_CHECKS),
        }
    }
}

impl LoginGuard {
    fn key(client: Option<IpAddr>, username: &str) -> [u8; 2] {
        let digest = Sha256::digest(format!("{client:?} {}", username.to_lowercase()));
        [digest[0], digest[1]]
    }

    /// Dihitung sebelum password diperiksa, supaya percobaan bersamaan tidak lolos.
    fn begin(&self, client: IpAddr, username: &str, now: Instant) -> Result<(), AppError> {
        let mut attempts = self
            .attempts
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        for (scope, max) in [(Some(client), MAX_ATTEMPTS), (None, MAX_ATTEMPTS_PER_NAME)] {
            let entry = attempts
                .entry(Self::key(scope, username))
                .or_insert((now, 0));
            if now.duration_since(entry.0) >= ATTEMPT_WINDOW {
                *entry = (now, 0);
            }
            if entry.1 >= max {
                return Err(AppError::TooManyAttempts);
            }
            entry.1 += 1;
        }
        Ok(())
    }

    fn succeeded(&self, client: IpAddr, username: &str) {
        let mut attempts = self
            .attempts
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        for scope in [Some(client), None] {
            attempts.remove(&Self::key(scope, username));
        }
    }

    async fn check(
        &self,
        client: IpAddr,
        username: &str,
        password: Secret,
        stored: Option<String>,
    ) -> Result<bool, AppError> {
        self.begin(client, username, Instant::now())?;
        let _slot = self
            .checks
            .acquire()
            .await
            .map_err(|_| AppError::Internal("login guard closed".into()))?;
        let matches = password::verify(password, stored).await?;
        if matches {
            self.succeeded(client, username);
        }
        Ok(matches)
    }
}

/// Nama yang salah dan password yang salah sengaja tidak dibedakan.
pub async fn login(
    pool: &PgPool,
    guard: &LoginGuard,
    client: IpAddr,
    username: &str,
    password: Secret,
) -> Result<JobToken, AppError> {
    let account = repo::find_account(pool, username).await?;
    let stored = account
        .as_ref()
        .map(|account| account.password_hash.clone());
    let matches = guard.check(client, username, password, stored).await?;
    let Some(account) = account else {
        return Err(AppError::InvalidLogin);
    };
    let mut tx = pool.begin().await?;
    if !matches {
        repo::log(&mut tx, account.id, "login_failed", json!({})).await?;
        tx.commit().await?;
        return Err(AppError::InvalidLogin);
    }
    let token = JobToken::generate()?;
    repo::open_session(&mut tx, account.id, &token.hash(), SESSION_HOURS).await?;
    repo::log(&mut tx, account.id, "login", json!({})).await?;
    tx.commit().await?;
    Ok(token)
}

pub async fn authorize(pool: &PgPool, token: &JobToken) -> Result<Session, AppError> {
    repo::find_session(pool, &token.hash())
        .await?
        .ok_or(AppError::NotSignedIn)
}

pub async fn logout(pool: &PgPool, session: &Session) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    repo::close_session(&mut tx, session.session_id).await?;
    repo::log(&mut tx, session.user_id, "logout", json!({})).await?;
    tx.commit().await?;
    Ok(())
}

/// Sesi lain milik akun ini ikut ditutup.
pub async fn change_password(
    pool: &PgPool,
    guard: &LoginGuard,
    client: IpAddr,
    session: &Session,
    current: Secret,
    new: Secret,
) -> Result<(), AppError> {
    password::check_strength(&new)?;
    let stored = repo::find_account(pool, &session.username)
        .await?
        .map(|account| account.password_hash);
    if !guard
        .check(client, &session.username, current, stored)
        .await?
    {
        return Err(AppError::WrongPassword);
    }
    let hash = password::hash(new).await?;
    let mut tx = pool.begin().await?;
    repo::set_password(&mut tx, session.user_id, &hash).await?;
    repo::close_sessions(&mut tx, session.user_id, Some(session.session_id)).await?;
    repo::log(&mut tx, session.user_id, "password_changed", json!({})).await?;
    tx.commit().await?;
    Ok(())
}

/// Membuat akun atau mengatur ulang password-nya. Password hanya dikembalikan sekali di sini.
pub async fn create_account(
    pool: &PgPool,
    username: &str,
    role: AdminRole,
) -> Result<Secret, AppError> {
    let valid = (3..=50).contains(&username.len())
        && username
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b));
    if !valid {
        return Err(AppError::InvalidOptions(
            "Nama akun harus 3 sampai 50 huruf, angka, titik, garis bawah, atau tanda hubung.",
        ));
    }
    let password = password::generate()?;
    let hash = password::hash(password.clone()).await?;
    let mut tx = pool.begin().await?;
    let id = repo::save_account(&mut tx, username, &hash, role).await?;
    repo::close_sessions(&mut tx, id, None).await?;
    repo::log(&mut tx, id, "account_saved", json!({ "role": role })).await?;
    tx.commit().await?;
    Ok(password)
}

const MAX_UPLOAD_MB: &str = "max_upload_mb";
const RETENTION_MINUTES: &str = "retention_minutes";
const MB: u64 = 1024 * 1024;

/// Batas yang berlaku sekarang: pilihan admin, atau nilai environment jika belum diatur.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    pub max_upload_bytes: u64,
    pub retention: Retention,
}

impl Settings {
    pub fn from_config(config: &Config) -> Self {
        Self {
            max_upload_bytes: config.max_upload_bytes,
            retention: config.retention,
        }
    }

    pub fn max_upload_mb(self) -> u64 {
        self.max_upload_bytes / MB
    }

    fn merge(config: &Config, stored: &[(String, serde_json::Value)]) -> Self {
        let number = |key: &str| {
            stored
                .iter()
                .find(|(name, _)| name == key)
                .and_then(|(_, value)| value.as_u64())
        };
        let defaults = Self::from_config(config);
        Self {
            // Environment tetap batas atas, misalnya setelah nilainya diturunkan.
            max_upload_bytes: number(MAX_UPLOAD_MB).map_or(defaults.max_upload_bytes, |mb| {
                (mb.max(1).saturating_mul(MB)).min(config.max_upload_bytes)
            }),
            retention: number(RETENTION_MINUTES)
                .and_then(|minutes| u32::try_from(minutes).ok())
                .and_then(Retention::from_minutes)
                .unwrap_or(defaults.retention),
        }
    }
}

pub async fn settings(pool: &PgPool, config: &Config) -> Result<Settings, AppError> {
    Ok(Settings::merge(config, &repo::read_settings(pool).await?))
}

/// Masa simpan baru hanya berlaku untuk job yang belum menerima unggahan.
pub async fn update_settings(
    pool: &PgPool,
    config: &Config,
    session: &Session,
    max_upload_mb: u64,
    retention_minutes: u32,
) -> Result<Settings, AppError> {
    if session.role != AdminRole::Admin {
        return Err(AppError::Forbidden);
    }
    if !(1..=config.max_upload_bytes / MB).contains(&max_upload_mb) {
        return Err(AppError::InvalidOptions(
            "Batas ukuran file di luar rentang yang diizinkan server.",
        ));
    }
    let retention = Retention::from_minutes(retention_minutes).ok_or(AppError::InvalidOptions(
        "Masa simpan harus antara 5 dan 30 menit.",
    ))?;
    let mut tx = pool.begin().await?;
    let before = Settings::merge(config, &repo::read_settings(&mut *tx).await?);
    let after = Settings {
        max_upload_bytes: max_upload_mb * MB,
        retention,
    };
    if before != after {
        for (key, value) in [
            (MAX_UPLOAD_MB, json!(max_upload_mb)),
            (RETENTION_MINUTES, json!(retention_minutes)),
        ] {
            repo::write_setting(&mut tx, key, value, session.user_id).await?;
        }
        let shown = |settings: Settings| {
            json!({
                MAX_UPLOAD_MB: settings.max_upload_mb(),
                RETENTION_MINUTES: settings.retention.minutes(),
            })
        };
        let details = json!({ "before": shown(before), "after": shown(after) });
        repo::log(&mut tx, session.user_id, "settings_changed", details).await?;
    }
    tx.commit().await?;
    Ok(after)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attempts_are_limited_per_address_and_name() {
        let guard = LoginGuard::default();
        let start = Instant::now();
        let [first, second] = [1, 2].map(|last| IpAddr::from([203, 0, 113, last]));
        for _ in 0..MAX_ATTEMPTS {
            assert!(guard.begin(first, "Budi", start).is_ok());
        }
        assert!(matches!(
            guard.begin(first, "budi", start),
            Err(AppError::TooManyAttempts)
        ));
        assert!(guard.begin(first, "siti", start).is_ok());
        // Pemilik akun tetap bisa masuk dari alamatnya sendiri.
        assert!(guard.begin(second, "budi", start).is_ok());
        assert!(guard.begin(first, "budi", start + ATTEMPT_WINDOW).is_ok());
        guard.succeeded(first, "budi");
        for _ in 0..MAX_ATTEMPTS {
            assert!(guard.begin(first, "budi", start).is_ok());
        }
    }

    #[test]
    fn spread_out_guessing_is_limited_too() {
        let guard = LoginGuard::default();
        let now = Instant::now();
        let accepted = (0..=250_u8)
            .filter(|last| {
                let client = IpAddr::from([203, 0, 113, *last]);
                guard.begin(client, "budi", now).is_ok()
            })
            .count();
        assert_eq!(accepted, MAX_ATTEMPTS_PER_NAME as usize);
    }
}
