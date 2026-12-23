//! Konversi yang dikerjakan program ini sendiri di dalam proses anak.

use std::{
    ffi::OsString,
    path::{Path, PathBuf},
};

use pdf_studio_core::{
    errors::AppError,
    processing::options::{ImageFormat, NumberFormat, PageSize},
};

use super::{Finished, Run};
use crate::child::{IMAGES_TO_PDF, PDF_TO_OFFICE, RENDER_PAGES, Refusal};

#[derive(Debug, Clone, Copy)]
pub enum OfficeKind {
    Docx,
    Xlsx(NumberFormat),
    Pptx,
}

impl Run<'_> {
    pub async fn pdf_to_office(
        &self,
        input: &Path,
        kind: OfficeKind,
        output: &Path,
    ) -> Result<(), AppError> {
        // Rotasi halaman diratakan dulu supaya posisi teks sesuai dengan yang terlihat.
        let flat = self.scratch.path("rata");
        self.flatten_rotation(input, &flat).await?;
        let (name, numbers) = match kind {
            OfficeKind::Docx => ("docx", NumberFormat::Auto),
            OfficeKind::Xlsx(numbers) => ("xlsx", numbers),
            OfficeKind::Pptx => ("pptx", NumberFormat::Auto),
        };
        let numbers = match numbers {
            NumberFormat::Auto => "auto",
            NumberFormat::Indonesian => "indonesian",
            NumberFormat::English => "english",
        };
        let args: [OsString; 6] = [
            PDF_TO_OFFICE.into(),
            self.engine.pdfium.clone().into(),
            name.into(),
            numbers.into(),
            flat.into(),
            output.into(),
        ];
        let finished = self.exec(&self.engine.own_exe, args).await?;
        check(&finished, "pdf to office")
    }

    /// Satu gambar per halaman yang diminta, terurut sesuai permintaan.
    pub async fn render_pages(
        &self,
        input: &Path,
        format: ImageFormat,
        dpi: u16,
        pages: &[u32],
    ) -> Result<Vec<PathBuf>, AppError> {
        const NAME: &str = "gambar-";
        let list: Vec<_> = pages.iter().map(u32::to_string).collect();
        let args: [OsString; 7] = [
            RENDER_PAGES.into(),
            self.engine.pdfium.clone().into(),
            match format {
                ImageFormat::Jpeg => "jpeg",
                ImageFormat::Png => "png",
            }
            .into(),
            dpi.to_string().into(),
            list.join(",").into(),
            input.into(),
            self.scratch.path(NAME).into(),
        ];
        let finished = self.exec(&self.engine.own_exe, args).await?;
        check(&finished, "render")?;
        let files = self
            .scratch
            .list(NAME)
            .map_err(|error| AppError::Internal(format!("list images: {:?}", error.kind())))?;
        if files.len() != pages.len() {
            return Err(AppError::ProcessingFailed(format!(
                "render produced {} files",
                files.len()
            )));
        }
        Ok(files)
    }

    pub async fn images_to_pdf(
        &self,
        inputs: &[PathBuf],
        size: PageSize,
        output: &Path,
    ) -> Result<(), AppError> {
        let size = match size {
            PageSize::Fit => "fit",
            PageSize::A4 => "a4",
        };
        let mut args: Vec<OsString> = vec![IMAGES_TO_PDF.into(), size.into(), output.into()];
        args.extend(inputs.iter().map(OsString::from));
        let finished = self.exec(&self.engine.own_exe, args).await?;
        check(&finished, "images to pdf").map_err(|error| {
            let position = finished
                .stdout
                .lines()
                .last()
                .and_then(|line| line.trim().parse().ok());
            match (position, &error) {
                (Some(position), AppError::CorruptFile | AppError::ImageTooLarge)
                    if inputs.len() > 1 =>
                {
                    AppError::InFile {
                        position,
                        source: Box::new(error),
                    }
                }
                _ => error,
            }
        })
    }
}

pub(super) fn check(finished: &Finished, action: &str) -> Result<(), AppError> {
    if finished.status.success() {
        return Ok(());
    }
    let code = finished.status.code();
    Err(match code.and_then(Refusal::from_code) {
        Some(Refusal::Corrupt) => AppError::CorruptFile,
        Some(Refusal::NeedsOcr) => AppError::NeedsOcr,
        Some(Refusal::NoTables) => AppError::NoTables,
        Some(Refusal::ImageTooLarge) => AppError::ImageTooLarge,
        Some(Refusal::UnsupportedText) => AppError::UnsupportedText,
        None => AppError::ProcessingFailed(format!("{action}: {code:?}")),
    })
}
