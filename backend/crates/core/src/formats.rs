//! Pengenalan jenis file dari isinya, bukan dari nama atau Content-Type.

use std::{
    fs::File,
    io::{self, Read, Seek, SeekFrom},
    path::Path,
};

use serde::Serialize;
use utoipa::ToSchema;

use crate::errors::AppError;

/// Banyak PDF nyata memiliki sedikit data sebelum header; pembaca umum menerima 1024 byte.
const PDF_HEADER_WINDOW: usize = 1024;
const MAX_OOXML_ENTRIES: usize = 10_000;
const MAX_OOXML_UNPACKED_BYTES: u64 = 1024 * 1024 * 1024;
const ZIP_END_RECORD_WINDOW: u64 = 65_557;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum FileFormat {
    Pdf,
    Docx,
    Xlsx,
    Pptx,
    Jpeg,
    Png,
}

impl FileFormat {
    pub fn mime(self) -> &'static str {
        match self {
            Self::Pdf => "application/pdf",
            Self::Docx => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
            Self::Xlsx => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            Self::Pptx => {
                "application/vnd.openxmlformats-officedocument.presentationml.presentation"
            }
            Self::Jpeg => "image/jpeg",
            Self::Png => "image/png",
        }
    }

    fn matches_extension(self, extension: &str) -> bool {
        let extension = extension.to_ascii_lowercase();
        match self {
            Self::Pdf => extension == "pdf",
            Self::Docx => extension == "docx",
            Self::Xlsx => extension == "xlsx",
            Self::Pptx => extension == "pptx",
            Self::Jpeg => extension == "jpg" || extension == "jpeg",
            Self::Png => extension == "png",
        }
    }
}

/// Memastikan isi, ekstensi, dan Content-Type sepakat. Operasi blocking.
pub fn identify(
    path: &Path,
    file_name: &str,
    claimed_type: Option<&str>,
    accepted: &[FileFormat],
) -> Result<FileFormat, AppError> {
    let format = detect(path)?.ok_or(AppError::UnsupportedFile)?;
    let extension = Path::new(file_name)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default();
    // Sebagian browser mengirim tipe generik ketika aplikasi Office tidak terpasang.
    let type_matches = claimed_type.is_none_or(|claimed| {
        let claimed = claimed.split(';').next().unwrap_or_default().trim();
        claimed.is_empty()
            || claimed.eq_ignore_ascii_case("application/octet-stream")
            || claimed.eq_ignore_ascii_case(format.mime())
    });
    if !format.matches_extension(extension) || !type_matches {
        return Err(AppError::FileMismatch);
    }
    if !accepted.contains(&format) {
        return Err(AppError::UnsupportedFile);
    }
    Ok(format)
}

fn detect(path: &Path) -> Result<Option<FileFormat>, AppError> {
    let failed = |error: io::Error| AppError::Internal(format!("read upload: {error}"));
    let mut file = File::open(path).map_err(failed)?;
    let mut head = Vec::with_capacity(PDF_HEADER_WINDOW);
    (&mut file)
        .take(PDF_HEADER_WINDOW as u64)
        .read_to_end(&mut head)
        .map_err(failed)?;

    if head.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Ok(Some(FileFormat::Png));
    }
    if head.starts_with(b"\xff\xd8\xff") {
        return Ok(Some(FileFormat::Jpeg));
    }
    if head.starts_with(b"PK\x03\x04") {
        return detect_ooxml(file);
    }
    if head.starts_with(b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1") {
        return if is_encrypted_office(file).map_err(failed)? {
            Err(AppError::PasswordProtected)
        } else {
            // DOC, XLS, PPT lama, atau file biner lain dengan wadah yang sama.
            Ok(None)
        };
    }
    if head.windows(5).any(|window| window == b"%PDF-") {
        return Ok(Some(FileFormat::Pdf));
    }
    Ok(None)
}

/// Dokumen Office berpassword dibungkus wadah OLE dengan stream bernama `EncryptedPackage`.
fn is_encrypted_office(mut file: File) -> io::Result<bool> {
    const NAME: &str = "EncryptedPackage";
    let name: Vec<u8> = NAME.encode_utf16().flat_map(u16::to_le_bytes).collect();
    file.seek(SeekFrom::Start(0))?;
    let mut reader = io::BufReader::with_capacity(256 * 1024, file);
    let mut window: Vec<u8> = Vec::new();
    loop {
        let read = (&mut reader).take(256 * 1024).read_to_end(&mut window)?;
        if window.windows(name.len()).any(|part| part == name) {
            return Ok(true);
        }
        if read == 0 {
            return Ok(false);
        }
        // Sisakan ujungnya, karena nama bisa terpotong di batas pembacaan.
        window.drain(..window.len().saturating_sub(name.len()));
    }
}

/// Hanya membaca daftar isi ZIP; tidak ada bagian yang diekstrak di sini.
fn detect_ooxml(mut file: File) -> Result<Option<FileFormat>, AppError> {
    if declared_entries(&mut file).map_err(|_| AppError::CorruptFile)? > MAX_OOXML_ENTRIES {
        return Err(AppError::CorruptFile);
    }
    let mut archive = zip::ZipArchive::new(file).map_err(|_| AppError::CorruptFile)?;
    if archive.len() > MAX_OOXML_ENTRIES {
        return Err(AppError::CorruptFile);
    }
    let mut unpacked = 0u64;
    for index in 0..archive.len() {
        let entry = archive
            .by_index_raw(index)
            .map_err(|_| AppError::CorruptFile)?;
        unpacked = unpacked.saturating_add(entry.size());
    }
    if unpacked > MAX_OOXML_UNPACKED_BYTES {
        return Err(AppError::CorruptFile);
    }
    let has = |name: &str| archive.index_for_name(name).is_some();
    if !has("[Content_Types].xml") {
        return Ok(None);
    }
    Ok([
        ("word/document.xml", FileFormat::Docx),
        ("xl/workbook.xml", FileFormat::Xlsx),
        ("ppt/presentation.xml", FileFormat::Pptx),
    ]
    .into_iter()
    .find_map(|(part, format)| has(part).then_some(format)))
}

/// Jumlah entri menurut penutup ZIP, dibaca sebelum daftar isi dimuat ke memori.
fn declared_entries(file: &mut File) -> io::Result<usize> {
    let length = file.seek(SeekFrom::End(0))?;
    file.seek(SeekFrom::Start(
        length.saturating_sub(ZIP_END_RECORD_WINDOW),
    ))?;
    let mut tail = Vec::new();
    file.take(ZIP_END_RECORD_WINDOW).read_to_end(&mut tail)?;
    tail.windows(12)
        .rev()
        .find(|window| window.starts_with(b"PK\x05\x06"))
        .map(|window| usize::from(u16::from_le_bytes([window[10], window[11]])))
        .ok_or_else(|| io::Error::from(io::ErrorKind::InvalidData))
}

/// Nama untuk ditampilkan saja; tidak pernah dipakai sebagai path.
pub fn display_name(raw: &str) -> String {
    const MAX_CHARS: usize = 200;
    let base = raw.rsplit(['/', '\\']).next().unwrap_or_default();
    let clean: String = base
        .chars()
        .filter(|c| !c.is_control() && !is_text_direction_mark(*c))
        .collect::<String>()
        .trim()
        .to_owned();
    if clean.is_empty() || clean.chars().all(|c| c == '.') {
        return "dokumen".into();
    }
    let total = clean.chars().count();
    if total <= MAX_CHARS {
        return clean;
    }
    // Bagian akhir dipertahankan supaya ekstensi tetap terlihat.
    let tail: String = clean.chars().skip(total - 20).collect();
    let head: String = clean.chars().take(MAX_CHARS - 21).collect();
    format!("{head}…{tail}")
}

/// Karakter ini dapat membalik tampilan nama, misalnya menyamarkan ekstensi.
fn is_text_direction_mark(c: char) -> bool {
    matches!(c, '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn identify_bytes(
        bytes: &[u8],
        name: &str,
        mime: Option<&str>,
    ) -> Result<FileFormat, AppError> {
        let path = std::env::temp_dir().join(format!("pdf-studio-{}", uuid::Uuid::new_v4()));
        std::fs::write(&path, bytes).unwrap();
        let result = identify(&path, name, mime, &[FileFormat::Pdf, FileFormat::Png]);
        std::fs::remove_file(&path).unwrap();
        result
    }

    #[test]
    fn content_name_and_type_must_agree() {
        let pdf = b"%PDF-1.7\n";
        assert_eq!(
            identify_bytes(pdf, "a.PDF", Some("application/pdf")).unwrap(),
            FileFormat::Pdf
        );
        assert!(identify_bytes(pdf, "a.pdf", Some("application/octet-stream")).is_ok());
        assert!(identify_bytes(pdf, "a.pdf", None).is_ok());
        for (bytes, name, mime) in [
            (&pdf[..], "a.png", None),
            (&pdf[..], "a", None),
            (&pdf[..], "a.pdf", Some("image/png")),
        ] {
            assert!(matches!(
                identify_bytes(bytes, name, mime),
                Err(AppError::FileMismatch)
            ));
        }
        assert!(matches!(
            identify_bytes(b"MZ\x90\x00", "a.pdf", Some("application/pdf")),
            Err(AppError::UnsupportedFile)
        ));
        assert!(matches!(
            identify_bytes(b"\xff\xd8\xff\xe0", "a.jpg", None),
            Err(AppError::UnsupportedFile)
        ));
        let mut locked = b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1".to_vec();
        locked.resize(3000, 0);
        assert!(matches!(
            identify_bytes(&locked, "a.docx", None),
            Err(AppError::UnsupportedFile)
        ));
        locked.extend("EncryptedPackage".encode_utf16().flat_map(u16::to_le_bytes));
        assert!(matches!(
            identify_bytes(&locked, "a.docx", None),
            Err(AppError::PasswordProtected)
        ));
        assert!(matches!(
            identify_bytes(b"PK\x03\x04rusak", "a.docx", None),
            Err(AppError::CorruptFile)
        ));
    }

    #[test]
    fn display_name_drops_paths_and_hidden_characters() {
        assert_eq!(display_name("../../etc/passwd"), "passwd");
        assert_eq!(display_name("C:\\Users\\a\\laporan.pdf"), "laporan.pdf");
        assert_eq!(display_name("a\u{202e}fdp.exe\r\n"), "afdp.exe");
        assert_eq!(display_name(".."), "dokumen");
        let long = display_name(&format!("{}.pdf", "a".repeat(500)));
        assert_eq!(long.chars().count(), 200);
        assert!(long.ends_with(".pdf"));
    }
}
