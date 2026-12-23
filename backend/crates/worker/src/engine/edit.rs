//! Pekerjaan editor dan OCR yang menulis ulang dokumen.

use std::{
    ffi::OsString,
    path::{Path, PathBuf},
};

use pdf_studio_core::errors::AppError;
use uuid::Uuid;

use super::{Run, convert::check};
use crate::child::{EDIT_PAGES, OCR_MERGE, OCR_PAGE};

/// Ukuran hasil render, ukuran setelah diluruskan, dan sudutnya, seperti dicetak proses anak.
#[derive(Debug, Clone)]
pub struct Geometry(String);

impl Geometry {
    pub fn straightened(&self) -> bool {
        self.0.rsplit(' ').next() != Some("0")
    }
}

pub enum Prepared {
    HasText,
    Blank,
    Scan(Geometry),
}

/// Hasil Tesseract untuk satu halaman.
pub struct Recognized {
    pub text: String,
    /// Rata-rata keyakinan per kata, 0 sampai 100. Kosong jika tidak ada kata.
    pub confidence: Option<f32>,
    /// PDF berisi teks tak terlihat seukuran gambar.
    pub layer: PathBuf,
}

impl Run<'_> {
    pub async fn edit_pages(
        &self,
        input: &Path,
        edits: &Path,
        images: &[(Uuid, PathBuf)],
        output: &Path,
    ) -> Result<(), AppError> {
        let mut args: Vec<OsString> =
            vec![EDIT_PAGES.into(), input.into(), edits.into(), output.into()];
        for (id, path) in images {
            args.extend([id.simple().to_string().into(), path.into()]);
        }
        let finished = self.exec(&self.engine.own_exe, args).await?;
        check(&finished, "edit")
    }

    /// Merender halaman untuk OCR. Halaman yang sudah punya teks ditulis ke `text`.
    pub async fn prepare_ocr(
        &self,
        input: &Path,
        page: u32,
        picture: &Path,
        text: &Path,
    ) -> Result<Prepared, AppError> {
        let args: [OsString; 6] = [
            OCR_PAGE.into(),
            self.engine.pdfium.clone().into(),
            page.to_string().into(),
            input.into(),
            picture.into(),
            text.into(),
        ];
        let finished = self.exec(&self.engine.own_exe, args).await?;
        check(&finished, "prepare OCR")?;
        match finished.stdout.trim().split_once(' ') {
            None if finished.stdout.trim() == "text" => Ok(Prepared::HasText),
            None if finished.stdout.trim() == "blank" => Ok(Prepared::Blank),
            Some(("scan", geometry)) => Ok(Prepared::Scan(Geometry(geometry.to_owned()))),
            _ => Err(AppError::ProcessingFailed("prepare OCR: no answer".into())),
        }
    }

    pub fn has_language(&self, code: &str) -> bool {
        self.engine
            .tessdata
            .join(format!("{code}.traineddata"))
            .is_file()
    }

    pub async fn recognize(
        &self,
        picture: &Path,
        languages: &[String],
        name: &Path,
    ) -> Result<Recognized, AppError> {
        let mut args: Vec<OsString> = vec![
            picture.into(),
            name.into(),
            "--tessdata-dir".into(),
            self.engine.tessdata.clone().into(),
            "-l".into(),
            languages.join("+").into(),
            // Tata letak otomatis termasuk mengenali halaman yang terputar 90 atau 180 derajat.
            "--psm".into(),
            "1".into(),
        ];
        for setting in [
            "textonly_pdf=1",
            "tessedit_create_pdf=1",
            "tessedit_create_txt=1",
            "tessedit_create_tsv=1",
        ] {
            args.extend(["-c".into(), setting.into()]);
        }
        let finished = self.exec(&self.engine.tesseract, args).await?;
        if !finished.status.success() {
            return Err(AppError::ProcessingFailed(format!(
                "tesseract: {:?}",
                finished.status.code()
            )));
        }
        let file = |extension: &str| name.with_extension(extension);
        let read = async |path: PathBuf| {
            let content = tokio::fs::read(&path)
                .await
                .map_err(|error| AppError::ProcessingFailed(format!("OCR: {:?}", error.kind())))?;
            let _ = tokio::fs::remove_file(path).await;
            Ok::<_, AppError>(String::from_utf8_lossy(&content).into_owned())
        };
        Ok(Recognized {
            text: read(file("txt")).await?,
            confidence: confidence(&read(file("tsv")).await?),
            layer: file("pdf"),
        })
    }

    /// Menempelkan lapisan teks tak terlihat; tampilan halaman tidak berubah.
    pub async fn merge_ocr(
        &self,
        input: &Path,
        layers: &[(u32, Geometry, PathBuf)],
        output: &Path,
    ) -> Result<(), AppError> {
        let list = self.scratch.path("lapisan");
        let mut lines = String::new();
        for (page, geometry, path) in layers {
            let path = path
                .to_str()
                .ok_or_else(|| AppError::Internal("path is not unicode".into()))?;
            lines.push_str(&format!("{page} {} {path}\n", geometry.0));
        }
        tokio::fs::write(&list, lines)
            .await
            .map_err(|error| AppError::Internal(format!("write list: {:?}", error.kind())))?;
        let args: [OsString; 4] = [OCR_MERGE.into(), input.into(), list.into(), output.into()];
        let finished = self.exec(&self.engine.own_exe, args).await?;
        check(&finished, "merge OCR")
    }
}

/// Rata-rata kolom `conf` dari baris kata di keluaran TSV, dibobot panjang katanya.
fn confidence(tsv: &str) -> Option<f32> {
    let (mut total, mut letters) = (0.0, 0.0);
    for line in tsv.lines() {
        let columns: Vec<_> = line.split('\t').collect();
        let [level, .., conf, word] = columns[..] else {
            continue;
        };
        let length = word.trim().chars().count() as f32;
        if level == "5"
            && length > 0.0
            && let Ok(conf) = conf.parse::<f32>()
        {
            total += conf.clamp(0.0, 100.0) * length;
            letters += length;
        }
    }
    (letters > 0.0).then(|| total / letters)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn confidence_ignores_structure_rows_and_empty_words() {
        let tsv = "level\tpage_num\tconf\ttext\n1\t1\t-1\t\n5\t1\t90.5\tabc\n5\t1\t50.5\td\n\
                   5\t1\t10\t \n";
        assert_eq!(confidence(tsv), Some(80.5));
        assert_eq!(confidence("1\t1\t-1\t\n"), None);
    }
}
