//! Menjalankan engine sebagai proses anak yang dibatasi waktu, memori, ruang disk, dan bisa dihentikan.

mod convert;
mod edit;
mod guard;
pub mod images;
mod office;
pub mod qpdf;
mod repair;

pub use convert::OfficeKind;
pub use edit::{Geometry, Prepared, Recognized};

use std::{
    ffi::OsStr,
    path::{Path, PathBuf},
    process::{ExitStatus, Stdio},
    time::Duration,
};

use pdf_studio_core::{config::Config, errors::AppError, storage::Scratch};
use tokio::{
    io::{AsyncRead, AsyncReadExt},
    process::Command,
    time::Instant,
};
use tokio_util::sync::CancellationToken;

use crate::Limits;

const DISK_CHECK_EVERY: Duration = Duration::from_millis(250);
const MAX_OUTPUT_BYTES: u64 = 64 * 1024;

#[derive(Debug, Clone)]
pub struct Engine {
    qpdf: PathBuf,
    soffice: PathBuf,
    pdfium: PathBuf,
    tesseract: PathBuf,
    tessdata: PathBuf,
    /// Program ini sendiri, untuk pekerjaan Rust yang harus terisolasi.
    own_exe: PathBuf,
}

impl Engine {
    pub fn new(config: &Config, own_exe: &Path) -> Self {
        Self {
            qpdf: config.qpdf_path.clone(),
            soffice: config.soffice_path.clone(),
            pdfium: config.pdfium_path.clone(),
            tesseract: config.tesseract_path.clone(),
            tessdata: config.tessdata_path.clone(),
            own_exe: own_exe.to_owned(),
        }
    }

    pub async fn qpdf_version(&self) -> Result<String, std::io::Error> {
        let output = Command::new(&self.qpdf)
            .arg("--version")
            .stdin(Stdio::null())
            .kill_on_drop(true)
            .output()
            .await?;
        let text = String::from_utf8_lossy(&output.stdout);
        Ok(text.lines().next().unwrap_or_default().to_owned())
    }

    /// Pengaturan yang menunjuk ke file yang tidak ada, supaya ketahuan saat startup.
    pub fn missing(&self) -> Option<&'static str> {
        [
            (&self.soffice, "SOFFICE_PATH"),
            (&self.pdfium, "PDFIUM_PATH"),
            (&self.tesseract, "TESSERACT_PATH"),
            (&self.tessdata.join("pdf.ttf"), "TESSDATA_PATH"),
        ]
        .into_iter()
        .find_map(|(path, name)| (!path.is_file()).then_some(name))
    }

    /// Bahasa OCR yang terpasang. `osd` dipakai untuk orientasi, bukan bahasa.
    pub fn ocr_languages(&self) -> Vec<String> {
        let mut languages: Vec<String> = std::fs::read_dir(&self.tessdata)
            .into_iter()
            .flatten()
            .filter_map(|entry| {
                let name = entry.ok()?.file_name().into_string().ok()?;
                name.strip_suffix(".traineddata").map(str::to_owned)
            })
            .filter(|language| language != "osd")
            .collect();
        languages.sort();
        languages
    }

    pub fn start<'a>(
        &'a self,
        scratch: &'a Scratch,
        limits: Limits,
        cancel: CancellationToken,
    ) -> Run<'a> {
        Run {
            engine: self,
            scratch,
            deadline: Instant::now() + limits.timeout,
            max_bytes: limits.max_scratch_bytes,
            max_memory: limits.max_memory_bytes,
            cancel,
        }
    }
}

/// Satu pengerjaan task. Semua proses anak di dalamnya berbagi batas waktu dan disk yang sama.
pub struct Run<'a> {
    engine: &'a Engine,
    pub scratch: &'a Scratch,
    deadline: Instant,
    pub max_bytes: u64,
    max_memory: u64,
    pub cancel: CancellationToken,
}

struct Finished {
    status: ExitStatus,
    stdout: String,
    /// Hanya untuk dicocokkan. Tidak boleh masuk log karena bisa memuat isi dokumen atau path.
    stderr: String,
}

/// Bagian awal dari keluaran proses anak; sisanya dibuang supaya prosesnya tidak tertahan.
async fn read_text(pipe: Option<impl AsyncRead + Unpin>) -> std::io::Result<String> {
    let mut text = Vec::new();
    if let Some(mut pipe) = pipe {
        (&mut pipe)
            .take(MAX_OUTPUT_BYTES)
            .read_to_end(&mut text)
            .await?;
        tokio::io::copy(&mut pipe, &mut tokio::io::sink()).await?;
    }
    Ok(String::from_utf8_lossy(&text).into_owned())
}

impl Run<'_> {
    /// Argumen selalu berupa array, tanpa shell.
    async fn exec<S: AsRef<OsStr>>(
        &self,
        program: &Path,
        args: impl IntoIterator<Item = S>,
    ) -> Result<Finished, AppError> {
        self.spawn(program, args, None).await
    }

    /// Seperti `exec`, dengan folder sementara sendiri yang juga menjadi folder kerjanya.
    async fn exec_in<S: AsRef<OsStr>>(
        &self,
        temp: &Path,
        program: &Path,
        args: impl IntoIterator<Item = S>,
    ) -> Result<Finished, AppError> {
        self.spawn(program, args, Some(temp)).await
    }

    /// Lingkungan proses anak kosong, jadi tidak ada konfigurasi server yang ikut terbawa.
    async fn spawn<S: AsRef<OsStr>>(
        &self,
        program: &Path,
        args: impl IntoIterator<Item = S>,
        temp: Option<&Path>,
    ) -> Result<Finished, AppError> {
        let failed = |error: std::io::Error| {
            AppError::ProcessingFailed(format!("spawn: {:?}", error.kind()))
        };
        let mut command = Command::new(program);
        command
            .args(args)
            .env_clear()
            // Halaman OCR sudah dibagi ke beberapa proses; tanpa ini mereka berebut CPU.
            .env("OMP_THREAD_LIMIT", "1")
            .current_dir(temp.unwrap_or(self.scratch.dir()))
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        if let Some(temp) = temp {
            for name in ["TEMP", "TMP", "TMPDIR", "HOME"] {
                command.env(name, temp);
            }
        }
        #[cfg(windows)]
        if let Some(root) = std::env::var_os("SystemRoot") {
            command.env("SystemRoot", root);
        }
        let mut child = command.spawn().map_err(failed)?;
        let pid = child.id();
        if let Some(pid) = pid {
            guard::restrict(pid, self.max_memory, self.max_bytes);
        }
        let (stdout, stderr) = (child.stdout.take(), child.stderr.take());
        let result = {
            let finished = async {
                let (stdout, stderr) = tokio::join!(read_text(stdout), read_text(stderr));
                Ok(Finished {
                    status: child.wait().await.map_err(failed)?,
                    stdout: stdout.map_err(failed)?,
                    stderr: stderr.map_err(failed)?,
                })
            };
            tokio::select! {
                result = finished => result,
                error = self.interrupted() => Err(error),
                () = guard::memory_exceeded(pid, self.max_memory) => Err(AppError::TooComplex),
            }
        };
        if result.is_err() {
            // Menunggu prosesnya benar-benar mati supaya file kerjanya bisa dihapus.
            let _ = child.kill().await;
        }
        let finished = result?;
        // Proses singkat bisa selesai sebelum pemeriksaan berkala sempat berjalan.
        self.check_disk()?;
        Ok(finished)
    }

    fn check_disk(&self) -> Result<(), AppError> {
        if self.scratch.size() > self.max_bytes {
            return Err(AppError::OutputTooLarge);
        }
        Ok(())
    }

    async fn interrupted(&self) -> AppError {
        let watch_disk = async {
            loop {
                tokio::time::sleep(DISK_CHECK_EVERY).await;
                if let Err(error) = self.check_disk() {
                    return error;
                }
            }
        };
        tokio::select! {
            () = self.cancel.cancelled() => AppError::JobLocked,
            () = tokio::time::sleep_until(self.deadline) => AppError::ProcessingTimeout,
            error = watch_disk => error,
        }
    }
}
