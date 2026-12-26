//! Pekerjaan yang membuka dokumen di dalam proses anak. Satu proses menangani satu dokumen.
//!
//! Proses anak tidak menerima konfigurasi atau akses database, dan hanya melapor lewat kode keluar.

mod blank;
mod docx;
mod edit;
mod extract;
mod layout;
mod numbers;
mod ocr;
mod ooxml;
mod pictures;
mod pptx;
mod render;
mod salvage;
mod stamp;
mod xlsx;

use std::{ffi::OsString, fmt, path::Path, process::ExitCode};

use pdf_studio_core::processing::options::NumberFormat;

use crate::engine::images;

/// Alasan gagal yang perlu diketahui pengguna. Kegagalan lain cukup dilaporkan umum.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    Corrupt,
    /// Halaman hanya berisi gambar; teksnya harus dikenali dulu.
    NeedsOcr,
    NoTables,
    ImageTooLarge,
    /// Font editor tidak punya huruf yang dipakai.
    UnsupportedText,
}

impl Refusal {
    const ALL: [(Self, u8); 5] = [
        (Self::Corrupt, 10),
        (Self::NeedsOcr, 11),
        (Self::NoTables, 12),
        (Self::ImageTooLarge, 13),
        (Self::UnsupportedText, 14),
    ];

    pub fn from_code(code: i32) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find_map(|(refusal, known)| (i32::from(known) == code).then_some(refusal))
    }

    fn code(self) -> u8 {
        Self::ALL
            .into_iter()
            .find_map(|(refusal, code)| (refusal == self).then_some(code))
            .unwrap_or(1)
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for Refusal {}

pub const RENDER_PAGES: &str = "render-pages";
pub const IMAGES_TO_PDF: &str = "images-to-pdf";
pub const PDF_TO_OFFICE: &str = "pdf-to-office";
pub const EDIT_PAGES: &str = "edit-pages";
pub const SALVAGE: &str = "salvage";
pub const BLANK_PAGES: &str = "blank-pages";
pub const OCR_PAGE: &str = "ocr-page";
pub const OCR_MERGE: &str = "ocr-merge";

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// `None` jika argumen bukan perintah proses anak.
pub fn dispatch(args: &[OsString]) -> Option<ExitCode> {
    let (command, rest) = args.split_first()?;
    let result = match command.to_str()? {
        images::COMMAND => images::run_command(rest),
        RENDER_PAGES => render::run(rest),
        IMAGES_TO_PDF => pictures::run(rest),
        PDF_TO_OFFICE => to_office(rest),
        EDIT_PAGES => edit::run(rest),
        SALVAGE => salvage::run(rest),
        BLANK_PAGES => blank::run(rest),
        OCR_PAGE => ocr::prepare(rest),
        OCR_MERGE => ocr::merge(rest),
        _ => return None,
    };
    Some(match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => match error.downcast_ref::<Refusal>() {
            Some(refusal) => ExitCode::from(refusal.code()),
            None => ExitCode::FAILURE,
        },
    })
}

/// `<pustaka pdfium> <docx|xlsx|pptx> <format angka> <input> <output>`
fn to_office(args: &[OsString]) -> Result<()> {
    let [library, kind, numbers, input, output] = args else {
        return Err("argumen tidak lengkap".into());
    };
    let (input, output) = (Path::new(input), Path::new(output));
    let pages = extract::read(Path::new(library), input, kind != "xlsx")?;
    if pages.iter().map(|page| page.glyph_count()).sum::<usize>() == 0 {
        return Err(Refusal::NeedsOcr.into());
    }
    match kind.to_str() {
        Some("docx") => docx::write(pages, output),
        Some("pptx") => pptx::write(pages, output),
        Some("xlsx") => {
            let format = match numbers.to_str() {
                Some("indonesian") => NumberFormat::Indonesian,
                Some("english") => NumberFormat::English,
                _ => NumberFormat::Auto,
            };
            xlsx::write(pages, format, output)
        }
        _ => Err("format tidak dikenal".into()),
    }
}
