//! Pilihan proses yang dikirim pengguna. Aturan yang butuh jumlah halaman diperiksa worker.

use std::{collections::HashSet, fmt};

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::edit::{self, PageEdit};
use crate::errors::AppError;

/// Batas jumlah file hasil dari satu proses.
pub const MAX_OUTPUT_FILES: u32 = 500;
const MIN_NEW_PASSWORD: usize = 4;
const MAX_OCR_LANGUAGES: usize = 3;
const MIN_DPI: u16 = 72;
const MAX_DPI: u16 = 300;

/// Password dokumen. Tidak pernah tampil di log, dan tidak disimpan di database.
#[derive(Clone, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(transparent)]
pub struct Password(String);

impl Password {
    /// Batas panjang di standar PDF, dalam byte.
    const MAX_BYTES: usize = 127;

    pub fn expose(&self) -> &str {
        &self.0
    }

    fn validate(&self, min_chars: usize) -> Result<(), AppError> {
        let valid = self.0.chars().count() >= min_chars
            && self.0.len() <= Self::MAX_BYTES
            // Baris baru akan memulai argumen lain untuk qpdf.
            && !self.0.chars().any(char::is_control);
        if valid {
            Ok(())
        } else {
            Err(AppError::InvalidDocumentPassword)
        }
    }
}

impl fmt::Debug for Password {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[REDACTED]")
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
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
    #[serde(rename = "docx-to-pdf")]
    DocxToPdf {},
    #[serde(rename = "xlsx-to-pdf")]
    XlsxToPdf {},
    #[serde(rename = "pptx-to-pdf")]
    PptxToPdf {},
    #[serde(rename = "pdf-to-docx")]
    PdfToDocx {},
    #[serde(rename = "pdf-to-xlsx")]
    PdfToXlsx {
        #[serde(default)]
        numbers: NumberFormat,
    },
    #[serde(rename = "pdf-to-pptx")]
    PdfToPptx {},
    #[serde(rename = "image-to-pdf")]
    ImageToPdf {
        /// Semua gambar, dalam urutan halaman yang diinginkan.
        file_ids: Vec<Uuid>,
        page_size: PageSize,
    },
    #[serde(rename = "pdf-to-image")]
    PdfToImage {
        format: ImageFormat,
        /// Resolusi, 72 sampai 300.
        dpi: u16,
        /// Kosong berarti semua halaman.
        #[serde(default)]
        ranges: Vec<PageRange>,
    },
    Edit {
        /// Halaman yang dipertahankan, dalam urutan aslinya.
        pages: Vec<PageEdit>,
    },
    /// Isinya sama dengan `edit`; yang berbeda hanya halaman tool dan nama hasilnya.
    Sign {
        pages: Vec<PageEdit>,
    },
    Watermark {
        pages: Vec<PageEdit>,
    },
    #[serde(rename = "page-numbers")]
    PageNumbers {
        pages: Vec<PageEdit>,
    },
    Ocr {
        /// Kode bahasa Tesseract yang terpasang, misalnya `ind` dan `eng`.
        languages: Vec<String>,
    },
    Repair {},
    Lock {
        /// 4 karakter sampai 127 byte.
        password: Password,
    },
    Unlock {
        password: Password,
    },
}

/// Gaya penulisan angka di dokumen asal.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum NumberFormat {
    /// Ditebak dari isi tabel; angka yang bermakna ganda dibiarkan sebagai teks.
    #[default]
    Auto,
    /// 1.234,56
    Indonesian,
    /// 1,234.56
    English,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum PageSize {
    /// Halaman mengikuti bentuk gambar.
    Fit,
    /// Kertas A4 dengan margin, tegak atau mendatar mengikuti gambar.
    A4,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ImageFormat {
    Jpeg,
    Png,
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
            Self::DocxToPdf {} => "docx-to-pdf",
            Self::XlsxToPdf {} => "xlsx-to-pdf",
            Self::PptxToPdf {} => "pptx-to-pdf",
            Self::PdfToDocx {} => "pdf-to-docx",
            Self::PdfToXlsx { .. } => "pdf-to-xlsx",
            Self::PdfToPptx {} => "pdf-to-pptx",
            Self::ImageToPdf { .. } => "image-to-pdf",
            Self::PdfToImage { .. } => "pdf-to-image",
            Self::Edit { .. } => "edit",
            Self::Sign { .. } => "sign",
            Self::Watermark { .. } => "watermark",
            Self::PageNumbers { .. } => "page-numbers",
            Self::Ocr { .. } => "ocr",
            Self::Repair {} => "repair",
            Self::Lock { .. } => "lock",
            Self::Unlock { .. } => "unlock",
        }
    }

    /// Urutan file yang diminta, untuk tool yang menerima beberapa file.
    pub fn file_order(&self) -> Option<&[Uuid]> {
        match self {
            Self::Merge { file_ids } | Self::ImageToPdf { file_ids, .. } => Some(file_ids),
            _ => None,
        }
    }

    /// Isi yang ditambahkan ke halaman, untuk tool yang memakai mesin editor.
    pub fn page_edits(&self) -> Option<&[PageEdit]> {
        match self {
            Self::Edit { pages }
            | Self::Sign { pages }
            | Self::Watermark { pages }
            | Self::PageNumbers { pages } => Some(pages),
            _ => None,
        }
    }

    /// Bagian yang tidak boleh masuk database, dan opsi tanpa bagian itu.
    pub fn split_private(&self) -> Result<(Option<Vec<u8>>, Self), serde_json::Error> {
        let pages = Vec::new();
        let content = self.page_edits().map(serde_json::to_vec).transpose()?;
        Ok(match self {
            Self::Edit { .. } => (content, Self::Edit { pages }),
            Self::Sign { .. } => (content, Self::Sign { pages }),
            Self::Watermark { .. } => (content, Self::Watermark { pages }),
            Self::PageNumbers { .. } => (content, Self::PageNumbers { pages }),
            Self::Lock { password } => (
                Some(serde_json::to_vec(password)?),
                Self::Lock {
                    password: Password::default(),
                },
            ),
            Self::Unlock { password } => (
                Some(serde_json::to_vec(password)?),
                Self::Unlock {
                    password: Password::default(),
                },
            ),
            other => (None, other.clone()),
        })
    }

    /// Pemeriksaan yang tidak membutuhkan isi dokumen.
    pub fn validate(&self, max_pages: u32) -> Result<(), AppError> {
        if let Some(ids) = self.file_order() {
            let min = if matches!(self, Self::Merge { .. }) {
                2
            } else {
                1
            };
            if ids.len() < min as usize {
                return Err(AppError::NotEnoughFiles { min });
            }
            if ids.iter().collect::<HashSet<_>>().len() != ids.len() {
                return Err(AppError::InvalidOptions(
                    "Urutan file tidak sesuai dengan daftar file.",
                ));
            }
        }
        match self {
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
            Self::PdfToImage { dpi, ranges, .. } => {
                if !(MIN_DPI..=MAX_DPI).contains(dpi) {
                    return Err(AppError::InvalidOptions(
                        "Resolusi harus antara 72 dan 300 dpi.",
                    ));
                }
                if !ranges.is_empty() {
                    check_ranges(ranges, max_pages)?;
                }
            }
            Self::Edit { pages }
            | Self::Sign { pages }
            | Self::Watermark { pages }
            | Self::PageNumbers { pages } => edit::validate(pages, max_pages)?,
            Self::Ocr { languages } => {
                // Kode ini menjadi argumen program dan nama file, jadi bentuknya dibatasi ketat.
                let safe = |code: &String| {
                    (3..=16).contains(&code.len())
                        && code.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
                };
                if languages.is_empty()
                    || languages.len() > MAX_OCR_LANGUAGES
                    || !languages.iter().all(safe)
                {
                    return Err(AppError::InvalidOptions("Pilih satu sampai tiga bahasa."));
                }
            }
            Self::Lock { password } => password.validate(MIN_NEW_PASSWORD)?,
            Self::Unlock { password } => password.validate(1)?,
            Self::Merge { .. }
            | Self::Repair {}
            | Self::Compress { .. }
            | Self::DocxToPdf {}
            | Self::XlsxToPdf {}
            | Self::PptxToPdf {}
            | Self::PdfToDocx {}
            | Self::PdfToXlsx { .. }
            | Self::PdfToPptx {}
            | Self::ImageToPdf { .. } => {}
        }
        Ok(())
    }
}

fn check_ranges(ranges: &[PageRange], max_pages: u32) -> Result<(), AppError> {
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

impl SplitBy {
    fn validate(&self, max_pages: u32) -> Result<(), AppError> {
        match self {
            Self::EveryPage => Ok(()),
            Self::Chunks { size: 0 } => Err(AppError::InvalidOptions(
                "Jumlah halaman per file minimal 1.",
            )),
            Self::Chunks { .. } => Ok(()),
            Self::Ranges { ranges } | Self::Extract { ranges } => check_ranges(ranges, max_pages),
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
        let image = |dpi, ranges| json!({"tool": "pdf-to-image", "format": "png", "dpi": dpi, "ranges": ranges});
        assert_eq!(check(image(150, json!([]))), Ok(()));
        assert_eq!(check(image(301, json!([]))), Err("INVALID_OPTIONS"));
        assert_eq!(
            check(image(150, json!([{"from": 3, "to": 2}]))),
            Err("INVALID_OPTIONS")
        );
        assert_eq!(
            check(json!({"tool": "image-to-pdf", "file_ids": [], "page_size": "a4"})),
            Err("NOT_ENOUGH_FILES")
        );
        let edit = |pages| check(json!({"tool": "edit", "pages": pages}));
        let text = |x, color| {
            json!([{"page": 1, "objects": [
            {"type": "text", "x": x, "y": 1, "text": "a", "size": 12, "color": color}]}])
        };
        assert_eq!(edit(text(json!(5), "#1d4ed8")), Ok(()));
        assert_eq!(edit(text(json!(1e39), "#1d4ed8")), Err("INVALID_OPTIONS"));
        assert_eq!(edit(text(json!(5), "red")), Err("PARSE"));
        assert_eq!(edit(json!([])), Err("INVALID_OPTIONS"));
        assert_eq!(
            edit(json!([{"page": 2}, {"page": 1}])),
            Err("INVALID_OPTIONS")
        );
        assert_eq!(
            edit(json!([{"page": 1}, {"page": 1}])),
            Err("INVALID_OPTIONS")
        );
        let ocr = |languages| check(json!({"tool": "ocr", "languages": languages}));
        assert_eq!(ocr(json!(["ind", "eng"])), Ok(()));
        assert_eq!(ocr(json!([])), Err("INVALID_OPTIONS"));
        assert_eq!(ocr(json!(["../eng"])), Err("INVALID_OPTIONS"));
        assert_eq!(ocr(json!(["-psm"])), Err("INVALID_OPTIONS"));
        assert_eq!(check(json!({"tool": "docx-to-pdf"})), Ok(()));
        assert_eq!(
            check(json!({"tool": "docx-to-pdf", "filter": "x"})),
            Err("PARSE")
        );
    }

    /// Opsi disimpan sebagai JSON lalu dibaca worker, jadi tag-nya harus sama dengan ID tool.
    #[test]
    fn stored_tag_matches_the_tool_id() {
        for options in [
            ProcessOptions::DocxToPdf {},
            ProcessOptions::XlsxToPdf {},
            ProcessOptions::PptxToPdf {},
            ProcessOptions::PdfToDocx {},
            ProcessOptions::PdfToXlsx {
                numbers: NumberFormat::Auto,
            },
            ProcessOptions::PdfToPptx {},
            ProcessOptions::ImageToPdf {
                file_ids: vec![],
                page_size: PageSize::A4,
            },
            ProcessOptions::PdfToImage {
                format: ImageFormat::Jpeg,
                dpi: 150,
                ranges: vec![],
            },
            ProcessOptions::Edit { pages: vec![] },
            ProcessOptions::Sign { pages: vec![] },
            ProcessOptions::Watermark { pages: vec![] },
            ProcessOptions::PageNumbers { pages: vec![] },
            ProcessOptions::Ocr {
                languages: vec!["ind".into()],
            },
            ProcessOptions::Repair {},
            ProcessOptions::Lock {
                password: Password("rahasia".into()),
            },
            ProcessOptions::Unlock {
                password: Password("rahasia".into()),
            },
        ] {
            let stored = serde_json::to_value(&options).unwrap();
            assert_eq!(stored["tool"], options.tool_id());
            assert!(crate::processing::find_tool(options.tool_id()).is_some());
            assert_eq!(
                serde_json::from_value::<ProcessOptions>(stored).unwrap(),
                options
            );
        }
    }

    #[test]
    fn passwords_are_checked_and_never_shown() {
        let lock = |password: &str| check(json!({"tool": "lock", "password": password}));
        assert_eq!(lock("kucing hitam ñ"), Ok(()));
        for bad in ["abc", "baris\n--decrypt", &"a".repeat(128)] {
            assert_eq!(lock(bad), Err("INVALID_DOCUMENT_PASSWORD"));
        }
        assert_eq!(check(json!({"tool": "unlock", "password": "1"})), Ok(()));
        let options = ProcessOptions::Lock {
            password: Password("rahasia".into()),
        };
        let (private, public) = options.split_private().unwrap();
        assert_eq!(private.unwrap(), b"\"rahasia\"");
        assert!(!serde_json::to_string(&public).unwrap().contains("rahasia"));
        assert!(!format!("{options:?}").contains("rahasia"));
    }

    /// Tulisan di watermark dan gambar tanda tangan tidak boleh tersimpan di database.
    #[test]
    fn added_content_is_kept_out_of_the_database() {
        for tool in ["edit", "sign", "watermark", "page-numbers"] {
            let object = json!({"type": "text", "x": 0, "y": 0, "text": "rahasia", "size": 9,
                "color": "#000000"});
            let options: ProcessOptions = serde_json::from_value(
                json!({"tool": tool, "pages": [{"page": 1, "objects": [object]}]}),
            )
            .unwrap();
            assert!(options.validate(10).is_ok());
            let (private, public) = options.split_private().unwrap();
            assert!(
                String::from_utf8(private.unwrap())
                    .unwrap()
                    .contains("rahasia")
            );
            assert_eq!(
                serde_json::to_value(public).unwrap(),
                json!({"tool": tool, "pages": []})
            );
        }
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
