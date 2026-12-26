//! Memperbaiki PDF: qpdf lebih dulu, lalu penyelamatan objek jika qpdf menyerah.

use std::{
    ffi::OsString,
    path::{Path, PathBuf},
};

use pdf_studio_core::errors::AppError;

use super::Run;
use crate::child::{BLANK_PAGES, SALVAGE};

impl Run<'_> {
    /// Dokumen yang sudah disusun ulang beserta jumlah halamannya.
    pub async fn repair(&self, input: &Path) -> Result<(PathBuf, u32), AppError> {
        let path = self.scratch.path("perbaikan");
        if let Some(pages) = self.rewrite(input, &path).await? {
            return Ok((self.renew_if_broken(path).await?, pages));
        }
        let salvaged = self.scratch.path("selamat");
        let args: [OsString; 3] = [SALVAGE.into(), input.into(), (&salvaged).into()];
        let finished = self.exec(&self.engine.own_exe, args).await?;
        if finished.status.success() {
            let path = self.scratch.path("perbaikan-2");
            if let Some(pages) = self.rewrite(&salvaged, &path).await? {
                return Ok((self.renew_if_broken(path).await?, pages));
            }
        }
        Err(AppError::BeyondRepair)
    }

    /// `None` jika qpdf tidak bisa membaca dokumennya sama sekali.
    async fn rewrite(&self, input: &Path, output: &Path) -> Result<Option<u32>, AppError> {
        match self.normalize(input, output).await {
            Ok(()) => {}
            Err(AppError::ProcessingFailed(_)) => return Ok(None),
            Err(error) => return Err(error),
        }
        match self.count_pages(output).await {
            Ok(pages) => Ok(Some(pages)),
            Err(AppError::CorruptFile) => Ok(None),
            Err(error) => Err(error),
        }
    }

    pub async fn blank_pages(&self, input: &Path) -> Result<Vec<u32>, AppError> {
        let args: [OsString; 3] = [
            BLANK_PAGES.into(),
            (&self.engine.pdfium).into(),
            input.into(),
        ];
        let finished = self.exec(&self.engine.own_exe, args).await?;
        if !finished.status.success() {
            return Err(AppError::BeyondRepair);
        }
        Ok(finished
            .stdout
            .split_whitespace()
            .filter_map(|number| number.parse().ok())
            .collect())
    }
}
