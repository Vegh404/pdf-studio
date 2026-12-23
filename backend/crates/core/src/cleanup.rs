//! Aturan retensi file dan worker yang menghapusnya.

pub mod worker;

use chrono::{DateTime, TimeDelta, Utc};

pub const MIN_RETENTION_MINUTES: u32 = 5;
/// Batas produk. Database juga menegakkan batas ini lewat constraint.
pub const MAX_RETENTION_MINUTES: u32 = 30;

/// Durasi retensi yang sudah pasti berada dalam rentang yang diizinkan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Retention(u32);

impl Retention {
    pub fn from_minutes(minutes: u32) -> Option<Self> {
        (MIN_RETENTION_MINUTES..=MAX_RETENTION_MINUTES)
            .contains(&minutes)
            .then_some(Self(minutes))
    }

    pub fn minutes(self) -> u32 {
        self.0
    }

    pub fn expires_at(self, first_upload_at: DateTime<Utc>) -> DateTime<Utc> {
        first_upload_at + TimeDelta::minutes(i64::from(self.0))
    }
}

/// Akses ditolak tepat pada `expires_at`, bukan sesudahnya.
pub fn is_expired(expires_at: DateTime<Utc>, now: DateTime<Utc>) -> bool {
    now >= expires_at
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retention_cannot_exceed_thirty_minutes() {
        assert!(Retention::from_minutes(4).is_none());
        assert!(Retention::from_minutes(5).is_some());
        assert!(Retention::from_minutes(30).is_some());
        assert!(Retention::from_minutes(31).is_none());
    }

    #[test]
    fn expiry_boundary_is_exact() {
        let start = DateTime::from_timestamp(1_800_000_000, 0).unwrap();
        let expiry = Retention::from_minutes(30).unwrap().expires_at(start);
        assert_eq!((expiry - start).num_seconds(), 1800);
        assert!(!is_expired(expiry, expiry - TimeDelta::milliseconds(1)));
        assert!(is_expired(expiry, expiry));
    }
}
