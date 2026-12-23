//! Tipe rahasia yang dipakai token job dan login admin.

use std::fmt;

use sha2::{Digest, Sha256};

use crate::errors::AppError;

/// Nilai rahasia yang tidak pernah tampil lewat `Debug`, sehingga aman dari log.
#[derive(Clone, PartialEq, Eq)]
pub struct Secret(String);

impl Secret {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    /// Dipanggil hanya di titik yang benar-benar memerlukan nilai aslinya.
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[REDACTED]")
    }
}

const TOKEN_BYTES: usize = 32;

/// Token akses job atau sesi admin, 256 bit acak dalam bentuk heksadesimal. Database hanya menyimpan hash-nya.
#[derive(Debug, Clone)]
pub struct JobToken(Secret);

impl JobToken {
    pub fn generate() -> Result<Self, AppError> {
        let mut bytes = [0u8; TOKEN_BYTES];
        getrandom::fill(&mut bytes)
            .map_err(|error| AppError::Internal(format!("random source: {error}")))?;
        Ok(Self(Secret::new(hex::encode(bytes))))
    }

    /// Menolak bentuk yang salah lebih awal, sebelum menyentuh database.
    pub fn parse(value: &str) -> Option<Self> {
        let valid = value.len() == TOKEN_BYTES * 2 && value.bytes().all(|b| b.is_ascii_hexdigit());
        valid.then(|| Self(Secret::new(value)))
    }

    pub fn expose(&self) -> &str {
        self.0.expose()
    }

    /// SHA-256 cukup karena token sudah acak penuh; hash lambat hanya perlu untuk password.
    pub fn hash(&self) -> Vec<u8> {
        Sha256::digest(self.expose().as_bytes()).to_vec()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_never_reveals_value() {
        let secret = Secret::new("hunter2");
        assert_eq!(format!("{secret:?}"), "[REDACTED]");
        assert_eq!(secret.expose(), "hunter2");
        let token = JobToken::generate().unwrap();
        assert!(!format!("{token:?}").contains(token.expose()));
    }

    #[test]
    fn tokens_are_unique_and_round_trip() {
        let first = JobToken::generate().unwrap();
        let second = JobToken::generate().unwrap();
        assert_ne!(first.expose(), second.expose());
        assert_eq!(
            JobToken::parse(first.expose()).unwrap().hash(),
            first.hash()
        );
        assert_eq!(first.hash().len(), 32);
        assert!(JobToken::parse("pendek").is_none());
        assert!(JobToken::parse(&"z".repeat(64)).is_none());
    }
}
