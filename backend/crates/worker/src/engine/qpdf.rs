//! Operasi struktur PDF lewat qpdf: membaca, menyusun halaman, dan memeriksa hasil.

use std::{
    ffi::OsString,
    path::{Path, PathBuf},
};

use pdf_studio_core::errors::AppError;
use uuid::Uuid;

use super::{Finished, Run};

/// qpdf keluar dengan 3 jika berhasil dengan peringatan, misalnya untuk file yang diperbaiki.
fn succeeded(finished: &Finished) -> bool {
    matches!(finished.status.code(), Some(0 | 3))
}

fn args(parts: &[&str]) -> Vec<OsString> {
    parts.iter().map(OsString::from).collect()
}

impl Run<'_> {
    /// Argumen dikirim lewat file, karena daftar halaman bisa melebihi batas command line.
    async fn qpdf(&self, args: Vec<OsString>) -> Result<Finished, AppError> {
        self.exec(&self.engine.qpdf, args).await
    }

    async fn qpdf_from_file(&self, lines: &[OsString]) -> Result<Finished, AppError> {
        let list = self.scratch.path(&format!("args-{}", Uuid::new_v4()));
        let mut content = Vec::new();
        for line in lines {
            content.extend_from_slice(line.as_encoded_bytes());
            content.push(b'\n');
        }
        tokio::fs::write(&list, content)
            .await
            .map_err(|error| AppError::Internal(format!("write arguments: {:?}", error.kind())))?;
        let mut argument = OsString::from("@");
        argument.push(&list);
        self.qpdf(vec![argument]).await
    }

    /// Memastikan dokumen input bisa dibaca dan mengembalikan jumlah halamannya.
    pub async fn inspect(&self, path: &Path) -> Result<u32, AppError> {
        let encryption = self
            .qpdf(vec!["--requires-password".into(), path.into()])
            .await?;
        // 0: butuh password. 3: terenkripsi tanpa password buka. 2: tidak terenkripsi, atau rusak.
        if matches!(encryption.status.code(), Some(0 | 3)) {
            return Err(AppError::PasswordProtected);
        }
        let counted = self
            .qpdf(vec![
                "--no-warn".into(),
                "--show-npages".into(),
                path.into(),
            ])
            .await?;
        match counted.stdout.trim().parse() {
            Ok(pages) if pages > 0 && succeeded(&counted) => Ok(pages),
            _ => Err(AppError::CorruptFile),
        }
    }

    /// Membuka ulang hasil dan membaca seluruh stream-nya. Hasil yang gagal di sini tidak dirilis.
    pub async fn verify(&self, path: &Path, expected_pages: u32) -> Result<(), AppError> {
        let checked = self
            .qpdf(vec![
                "--no-warn".into(),
                "--check".into(),
                "--show-npages".into(),
                path.into(),
            ])
            .await?;
        let pages = checked
            .stdout
            .lines()
            .last()
            .and_then(|line| line.trim().parse().ok());
        if succeeded(&checked) && pages == Some(expected_pages) {
            Ok(())
        } else {
            Err(AppError::ProcessingFailed(format!(
                "verification: expected {expected_pages} pages, found {pages:?}"
            )))
        }
    }

    fn check_run(finished: &Finished, action: &str) -> Result<(), AppError> {
        if succeeded(finished) {
            return Ok(());
        }
        let code = finished.status.code();
        Err(AppError::ProcessingFailed(format!(
            "qpdf {action}: {code:?}"
        )))
    }

    /// Menyusun dokumen baru dari halaman beberapa file. `rotations` memakai nomor halaman hasil.
    ///
    /// `keep_document` mempertahankan data tingkat dokumen (bookmark, metadata) milik file itu.
    /// Tanpa itu, data tersebut dibuang supaya tidak membocorkan halaman yang tidak dipilih.
    pub async fn assemble(
        &self,
        sources: &[(PathBuf, String)],
        rotations: &[(u16, String)],
        keep_document: Option<&Path>,
        output: &Path,
    ) -> Result<(), AppError> {
        let mut lines = args(&["--no-warn"]);
        lines.push(keep_document.map_or_else(|| "--empty".into(), OsString::from));
        lines.push("--pages".into());
        for (path, pages) in sources {
            lines.push(path.into());
            lines.push(pages.into());
        }
        lines.push("--".into());
        for (degrees, pages) in rotations {
            lines.push(format!("--rotate=+{degrees}:{pages}").into());
        }
        lines.push(output.into());
        Self::check_run(&self.qpdf_from_file(&lines).await?, "assemble")
    }

    /// Membagi dokumen menjadi kelompok `size` halaman. Hasil terurut menurut halaman.
    pub async fn split_every(&self, input: &Path, size: u32) -> Result<Vec<PathBuf>, AppError> {
        const NAME: &str = "bagian-";
        let pattern = self.scratch.path(&format!("{NAME}%d"));
        let finished = self
            .qpdf(vec![
                "--no-warn".into(),
                format!("--split-pages={size}").into(),
                input.into(),
                pattern.into(),
            ])
            .await?;
        Self::check_run(&finished, "split")?;
        // qpdf menambahkan nol di depan nomor, jadi urutan nama sama dengan urutan halaman.
        self.scratch
            .list(NAME)
            .map_err(|error| AppError::Internal(format!("list parts: {:?}", error.kind())))
    }

    /// Menulis ulang tanpa object stream, bentuk yang bisa diolah lopdf.
    ///
    /// Daftar halaman disusun ulang: pohon yang rusak diperbaiki, dan halaman yang tercantum dua
    /// kali menjadi dua objek sehingga suntingan pada salah satunya tidak mengubah yang lain.
    pub async fn normalize(&self, input: &Path, output: &Path) -> Result<(), AppError> {
        let mut list = args(&["--no-warn", "--object-streams=disable"]);
        list.push(input.into());
        list.extend(args(&["--pages", ".", "1-z", "--"]));
        list.push(output.into());
        Self::check_run(&self.qpdf(list).await?, "normalize")
    }

    /// Memindahkan rotasi halaman ke dalam isinya.
    pub async fn flatten_rotation(&self, input: &Path, output: &Path) -> Result<(), AppError> {
        let mut list = args(&["--no-warn", "--flatten-rotation"]);
        list.extend([input.into(), output.into()]);
        Self::check_run(&self.qpdf(list).await?, "flatten rotation")
    }

    /// Mengemas struktur sekecil mungkin tanpa menyentuh gambar JPEG.
    pub async fn pack(&self, input: &Path, output: &Path) -> Result<(), AppError> {
        let mut list = args(&[
            "--no-warn",
            "--object-streams=generate",
            "--recompress-flate",
            "--compression-level=9",
        ]);
        list.extend([input.into(), output.into()]);
        Self::check_run(&self.qpdf(list).await?, "pack")
    }
}
