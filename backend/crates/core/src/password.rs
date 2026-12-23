//! Password admin. Hash lambat (Argon2id) supaya database yang bocor tetap sulit ditebak.

use std::sync::OnceLock;

use argon2::{
    Argon2,
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
};

use crate::{
    auth::{JobToken, Secret},
    errors::AppError,
};

pub const MIN_LENGTH: usize = 12;
/// Membatasi kerja hash untuk masukan yang sengaja dibuat sangat panjang.
pub const MAX_LENGTH: usize = 200;

pub fn check_strength(password: &Secret) -> Result<(), AppError> {
    let length = password.expose().chars().count();
    if (MIN_LENGTH..=MAX_LENGTH).contains(&length) {
        Ok(())
    } else {
        Err(AppError::WeakPassword)
    }
}

/// Password acak 128 bit dalam kelompok empat huruf, supaya mudah disalin.
pub fn generate() -> Result<Secret, AppError> {
    let random = JobToken::generate()?;
    let groups: Vec<_> = random.expose().as_bytes()[..32]
        .chunks(4)
        .map(|group| String::from_utf8_lossy(group).into_owned())
        .collect();
    Ok(Secret::new(groups.join("-")))
}

fn hash_now(password: &Secret) -> Result<String, AppError> {
    let hash: PasswordHash = Argon2::default()
        .hash_password(password.expose().as_bytes())
        .map_err(|error| AppError::Internal(format!("password hash: {error}")))?;
    Ok(hash.to_string())
}

fn verify_now(password: &Secret, stored: Option<&str>) -> Result<bool, AppError> {
    // Akun yang tidak ada tetap dihitung, supaya lamanya jawaban tidak membocorkan nama akun.
    static ABSENT: OnceLock<String> = OnceLock::new();
    let absent = match ABSENT.get() {
        Some(hash) => hash,
        None => {
            let hash = hash_now(&generate()?)?;
            ABSENT.get_or_init(|| hash)
        }
    };
    let hash = PasswordHash::new(stored.unwrap_or(absent))
        .map_err(|error| AppError::Internal(format!("stored password hash: {error}")))?;
    let matches = Argon2::default()
        .verify_password(password.expose().as_bytes(), &hash)
        .is_ok();
    Ok(matches && stored.is_some())
}

/// Dijalankan di thread terpisah karena sengaja berat.
pub async fn hash(password: Secret) -> Result<String, AppError> {
    tokio::task::spawn_blocking(move || hash_now(&password))
        .await
        .map_err(|_| AppError::Internal("password hashing panicked".into()))?
}

/// `stored` kosong berarti akunnya tidak ada; hasilnya selalu `false`.
pub async fn verify(password: Secret, stored: Option<String>) -> Result<bool, AppError> {
    tokio::task::spawn_blocking(move || verify_now(&password, stored.as_deref()))
        .await
        .map_err(|_| AppError::Internal("password check panicked".into()))?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_right_password_matches() {
        let password = generate().unwrap();
        assert!(check_strength(&password).is_ok());
        let hash = hash_now(&password).unwrap();
        assert!(hash.starts_with("$argon2id$"));
        assert!(verify_now(&password, Some(&hash)).unwrap());
        assert!(!verify_now(&Secret::new("salah"), Some(&hash)).unwrap());
        assert!(!verify_now(&password, None).unwrap());
    }

    #[test]
    fn length_is_limited_on_both_sides() {
        assert!(check_strength(&Secret::new("a".repeat(11))).is_err());
        assert!(check_strength(&Secret::new("a".repeat(12))).is_ok());
        assert!(check_strength(&Secret::new("a".repeat(201))).is_err());
    }
}
