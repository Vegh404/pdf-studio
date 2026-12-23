//! Pilihan proses yang dikirim pengguna. Aturan yang butuh jumlah halaman diperiksa worker.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::errors::AppError;

/// Batas jumlah file hasil dari satu proses.
pub const MAX_OUTPUT_FILES: u32 = 500;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(tag = "tool", rename_all = "snake_case", deny_unknown_fields)]
pub enum ProcessOptions {
    Merge {
        /// Semua file input, dalam urutan yang diinginkan.
        file_ids: Vec<Uuid>,
    },
    Split {
        by: SplitBy,
    },
    Organize {
        /// Isi dokumen hasil. Halaman yang tidak disebut terhapus; yang disebut dua kali terduplikasi.
        pages: Vec<PagePick>,
    },
    Compress {
        preset: CompressPreset,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(tag = "mode", rename_all = "snake_case", deny_unknown_fields)]
pub enum SplitBy {
    /// Setiap halaman menjadi satu file.
    EveryPage,
    /// Setiap rentang menjadi satu file.
    Ranges { ranges: Vec<PageRange> },
    /// Semua halaman terpilih menjadi satu file.
    Extract { ranges: Vec<PageRange> },
    /// Kelompok berisi `size` halaman; kelompok terakhir boleh lebih sedikit.
    Chunks { size: u32 },
}

/// Rentang inklusif, dimulai dari 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PageRange {
    pub from: u32,
    pub to: u32,
}

impl PageRange {
    pub fn count(self) -> u32 {
        self.to - self.from + 1
    }

    pub fn label(self) -> String {
        if self.from == self.to {
            self.from.to_string()
        } else {
            format!("{}-{}", self.from, self.to)
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PagePick {
    pub page: u32,
    /// Putaran tambahan searah jarum jam: 0, 90, 180, atau 270.
    #[serde(default)]
    pub rotate: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum CompressPreset {
    /// Hanya merapikan struktur, tanpa menurunkan kualitas.
    Light,
    Balanced,
    High,
}

impl ProcessOptions {
    pub fn tool_id(&self) -> &'static str {
        match self {
            Self::Merge { .. } => "merge",
            Self::Split { .. } => "split",
            Self::Organize { .. } => "organize",
            Self::Compress { .. } => "compress",
        }
    }

    /// Pemeriksaan yang tidak membutuhkan isi dokumen.
    pub fn validate(&self, max_pages: u32) -> Result<(), AppError> {
        match self {
            Self::Merge { file_ids } => {
                if file_ids.len() < 2 {
                    return Err(AppError::NotEnoughFiles { min: 2 });
                }
                if file_ids.iter().collect::<HashSet<_>>().len() != file_ids.len() {
                    return Err(AppError::InvalidOptions(
                        "Urutan file tidak sesuai dengan daftar file.",
                    ));
                }
            }
            Self::Split { by } => by.validate(max_pages)?,
            Self::Organize { pages } => {
                if pages.is_empty() {
                    return Err(AppError::InvalidOptions("Sisakan minimal satu halaman."));
                }
                if pages.len() > max_pages as usize {
                    return Err(AppError::TooManyPages { max: max_pages });
                }
                if pages.iter().any(|pick| pick.page == 0) {
                    return Err(AppError::InvalidOptions("Nomor halaman dimulai dari 1."));
                }
                if pages
                    .iter()
                    .any(|pick| !matches!(pick.rotate, 0 | 90 | 180 | 270))
                {
                    return Err(AppError::InvalidOptions(
                        "Putaran halaman harus kelipatan 90 derajat.",
                    ));
                }
            }
            Self::Compress { .. } => {}
        }
        Ok(())
    }
}

impl SplitBy {
    fn validate(&self, max_pages: u32) -> Result<(), AppError> {
        match self {
            Self::EveryPage => Ok(()),
            Self::Chunks { size: 0 } => Err(AppError::InvalidOptions(
                "Jumlah halaman per file minimal 1.",
            )),
            Self::Chunks { .. } => Ok(()),
            Self::Ranges { ranges } | Self::Extract { ranges } => {
                if ranges.is_empty() {
                    return Err(AppError::InvalidOptions("Isi minimal satu halaman."));
                }
                if ranges.iter().any(|r| r.from == 0 || r.to < r.from) {
                    return Err(AppError::InvalidOptions(
                        "Rentang halaman harus dimulai dari 1 dan berurutan naik.",
                    ));
                }
                if ranges.len() > MAX_OUTPUT_FILES as usize {
                    return Err(AppError::TooManyOutputs {
                        max: MAX_OUTPUT_FILES,
                    });
                }
                let total: u64 = ranges.iter().map(|r| u64::from(r.to - r.from) + 1).sum();
                if total > u64::from(max_pages) {
                    return Err(AppError::TooManyPages { max: max_pages });
                }
                Ok(())
            }
        }
    }

    /// Memeriksa pilihan terhadap jumlah halaman yang sebenarnya.
    pub fn check_pages(&self, pages: u32) -> Result<(), AppError> {
        let size = match self {
            Self::EveryPage => 1,
            Self::Chunks { size } => (*size).max(1),
            Self::Ranges { ranges } | Self::Extract { ranges } => {
                return if ranges.iter().any(|r| r.to > pages) {
                    Err(AppError::PageOutOfRange { pages })
                } else {
                    Ok(())
                };
            }
        };
        if pages.div_ceil(size) > MAX_OUTPUT_FILES {
            return Err(AppError::TooManyOutputs {
                max: MAX_OUTPUT_FILES,
            });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn check(value: serde_json::Value) -> Result<(), &'static str> {
        let options: ProcessOptions = serde_json::from_value(value).map_err(|_| "PARSE")?;
        options.validate(100).map_err(|error| error.code())
    }

    #[test]
    fn options_are_validated() {
        let ranges = |from, to| json!({"tool": "split", "by": {"mode": "ranges", "ranges": [{"from": from, "to": to}]}});
        assert_eq!(check(ranges(1, 100)), Ok(()));
        assert_eq!(check(ranges(0, 1)), Err("INVALID_OPTIONS"));
        assert_eq!(check(ranges(5, 4)), Err("INVALID_OPTIONS"));
        assert_eq!(check(ranges(1, 101)), Err("TOO_MANY_PAGES"));
        assert_eq!(check(ranges(1, u32::MAX)), Err("TOO_MANY_PAGES"));
        assert_eq!(
            check(json!({"tool": "split", "by": {"mode": "chunks", "size": 0}})),
            Err("INVALID_OPTIONS")
        );
        assert_eq!(
            check(json!({"tool": "organize", "pages": [{"page": 1, "rotate": 45}]})),
            Err("INVALID_OPTIONS")
        );
        assert_eq!(
            check(json!({"tool": "organize", "pages": [{"page": 1}, {"page": 1, "rotate": 270}]})),
            Ok(())
        );
        assert_eq!(
            check(json!({"tool": "organize", "pages": []})),
            Err("INVALID_OPTIONS")
        );
        assert_eq!(
            check(json!({"tool": "merge", "file_ids": [Uuid::nil(), Uuid::nil()]})),
            Err("INVALID_OPTIONS")
        );
        assert_eq!(
            check(json!({"tool": "compress", "preset": "light", "perintah": "x"})),
            Err("PARSE")
        );
    }

    #[test]
    fn pages_are_checked_against_the_document() {
        let ranges = SplitBy::Ranges {
            ranges: vec![PageRange { from: 1, to: 5 }],
        };
        assert!(ranges.check_pages(5).is_ok());
        assert!(matches!(
            ranges.check_pages(4),
            Err(AppError::PageOutOfRange { pages: 4 })
        ));
        assert!(SplitBy::EveryPage.check_pages(500).is_ok());
        assert!(SplitBy::EveryPage.check_pages(501).is_err());
        assert!(SplitBy::Chunks { size: 2 }.check_pages(1000).is_ok());
    }
}
