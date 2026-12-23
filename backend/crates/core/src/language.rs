//! Bahasa antarmuka yang didukung.

use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, sqlx::Type)]
#[sqlx(type_name = "text", rename_all = "lowercase")]
pub enum Language {
    #[default]
    Id,
    En,
}

impl Language {
    /// Membaca pilihan pertama di `Accept-Language`. Selain Indonesia berarti Inggris.
    pub fn from_header(value: Option<&str>) -> Self {
        let Some(first) = value.and_then(|value| value.split([',', ';', '-']).next()) else {
            return Self::default();
        };
        if first.trim().eq_ignore_ascii_case("id") {
            Self::Id
        } else {
            Self::En
        }
    }

    pub fn pick(self, id: &'static str, en: &'static str) -> &'static str {
        match self {
            Self::Id => id,
            Self::En => en,
        }
    }
}

/// Satu teks dalam semua bahasa yang didukung.
#[derive(Debug, Clone, Copy, Serialize, ToSchema)]
pub struct Text {
    pub id: &'static str,
    pub en: &'static str,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_picks_the_language() {
        for (header, expected) in [
            (None, Language::Id),
            (Some("id"), Language::Id),
            (Some("id-ID,id;q=0.9,en;q=0.8"), Language::Id),
            (Some("en-US,id;q=0.5"), Language::En),
            (Some("ja"), Language::En),
        ] {
            assert_eq!(Language::from_header(header), expected, "{header:?}");
        }
    }
}
