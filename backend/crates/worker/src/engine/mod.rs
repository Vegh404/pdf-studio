//! Menjalankan engine sebagai proses anak yang dibatasi waktu, ruang disk, dan bisa dihentikan.

pub mod images;
pub mod qpdf;

use std::{
    ffi::OsStr,
    path::{Path, PathBuf},
    process::{ExitStatus, Stdio},
    time::Duration,
};

use pdf_studio_core::{errors::AppError, storage::Scratch};
use tokio::{io::AsyncReadExt, process::Command, time::Instant};
use tokio_util::sync::CancellationToken;

use crate::Limits;

const DISK_CHECK_EVERY: Duration = Duration::from_millis(250);
const MAX_STDOUT_BYTES: u64 = 64 * 1024;

#[derive(Debug, Clone)]
pub struct Engine {
    qpdf: PathBuf,
    /// Program ini sendiri, untuk pekerjaan Rust yang harus terisolasi.
    own_exe: PathBuf,
}

impl Engine {
    pub fn new(qpdf: &Path, own_exe: &Path) -> Self {
        Self {
            qpdf: qpdf.to_owned(),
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
    pub cancel: CancellationToken,
}

struct Finished {
    status: ExitStatus,
    stdout: String,
}

impl Run<'_> {
    /// Argumen selalu berupa array, tanpa shell. Pesan error engine dibuang karena bisa memuat
    /// isi dokumen atau path.
    async fn exec<S: AsRef<OsStr>>(
        &self,
        program: &Path,
        args: impl IntoIterator<Item = S>,
    ) -> Result<Finished, AppError> {
        let failed = |error: std::io::Error| {
            AppError::ProcessingFailed(format!("spawn: {:?}", error.kind()))
        };
        let mut command = Command::new(program);
        command
            .args(args)
            .env_clear()
            .current_dir(self.scratch.dir())
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .kill_on_drop(true);
        #[cfg(windows)]
        if let Some(root) = std::env::var_os("SystemRoot") {
            command.env("SystemRoot", root);
        }
        let mut child = command.spawn().map_err(failed)?;
        let stdout = child.stdout.take();
        let result = {
            let finished = async {
                let mut text = Vec::new();
                if let Some(stdout) = stdout {
                    stdout
                        .take(MAX_STDOUT_BYTES)
                        .read_to_end(&mut text)
                        .await
                        .map_err(failed)?;
                }
                let status = child.wait().await.map_err(failed)?;
                Ok(Finished {
                    status,
                    stdout: String::from_utf8_lossy(&text).into_owned(),
                })
            };
            tokio::select! {
                result = finished => result,
                error = self.interrupted() => Err(error),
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
