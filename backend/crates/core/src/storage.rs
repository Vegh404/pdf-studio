//! Storage privat untuk file job. Semua path dibentuk dari UUID, bukan masukan pengguna.

use std::{
    io,
    path::{Component, Path, PathBuf},
};

use tokio::{fs, io::AsyncWriteExt};
use uuid::Uuid;

use crate::errors::AppError;

const INCOMING_DIR: &str = "incoming";
const INPUT_DIR: &str = "input";

fn failed(action: &'static str) -> impl Fn(io::Error) -> AppError {
    // Path tidak ikut dicatat; `kind` cukup untuk diagnosis.
    move |error| AppError::Internal(format!("storage {action}: {:?}", error.kind()))
}

#[derive(Debug, Clone)]
pub struct JobStorage {
    root: PathBuf,
}

impl JobStorage {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    /// Membuat root bila perlu dan memastikan direktori itu bisa ditulis.
    pub async fn prepare(&self) -> Result<(), AppError> {
        fs::create_dir_all(&self.root)
            .await
            .map_err(failed("create root"))?;
        let probe = self.root.join(format!(".write-check-{}", Uuid::new_v4()));
        fs::write(&probe, b"").await.map_err(failed("write root"))?;
        fs::remove_file(&probe).await.map_err(failed("write root"))
    }

    fn workspace(&self, job_id: Uuid) -> PathBuf {
        self.root.join(job_id.to_string())
    }

    /// Satu-satunya tempat folder job dibuat. Penulis lain tidak boleh membuatnya kembali.
    pub async fn create_workspace(&self, job_id: Uuid) -> Result<(), AppError> {
        let workspace = self.workspace(job_id);
        for directory in [
            workspace.clone(),
            workspace.join(INCOMING_DIR),
            workspace.join(INPUT_DIR),
        ] {
            let builder = fs::DirBuilder::new();
            #[cfg(unix)]
            let builder = {
                let mut private = builder;
                private.mode(0o700);
                private
            };
            builder
                .create(&directory)
                .await
                .map_err(failed("create workspace"))?;
        }
        Ok(())
    }

    /// Hanya untuk job yang gagal didaftarkan dan belum pernah menerima file.
    pub async fn discard_empty_workspace(&self, job_id: Uuid) {
        let workspace = self.workspace(job_id);
        for directory in [
            workspace.join(INCOMING_DIR),
            workspace.join(INPUT_DIR),
            workspace.clone(),
        ] {
            if fs::remove_dir(&directory).await.is_err() {
                tracing::warn!(%job_id, "empty workspace could not be removed");
                return;
            }
        }
    }

    pub async fn begin_upload(
        &self,
        job_id: Uuid,
        max_bytes: u64,
    ) -> Result<IncomingFile, AppError> {
        let name = Uuid::new_v4().simple().to_string();
        let path = self.workspace(job_id).join(INCOMING_DIR).join(&name);
        // create_new menolak file atau symlink yang sudah ada di lokasi ini.
        let file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .await
            .map_err(failed("create upload"))?;
        Ok(IncomingFile {
            file: Some(file),
            temp: TempPath(Some(path)),
            name,
            size: 0,
            max_bytes,
        })
    }

    /// Memindahkan upload yang sudah tervalidasi ke folder input.
    pub async fn accept_upload(
        &self,
        job_id: Uuid,
        upload: ReceivedFile,
    ) -> Result<StoredFile, AppError> {
        let relative_path = format!("{INPUT_DIR}/{}", upload.name);
        let target = self.workspace(job_id).join(INPUT_DIR).join(&upload.name);
        fs::rename(upload.path(), &target)
            .await
            .map_err(failed("accept upload"))?;
        upload.temp.keep();
        Ok(StoredFile {
            temp: TempPath(Some(target)),
            relative_path,
            internal_name: upload.name,
        })
    }

    /// Membuka file untuk dibaca setelah memastikan lokasinya di dalam workspace job.
    pub async fn open(&self, job_id: Uuid, relative_path: &str) -> Result<fs::File, AppError> {
        let path = self.resolve(job_id, relative_path).await?;
        fs::File::open(path).await.map_err(failed("open file"))
    }

    pub async fn remove(&self, job_id: Uuid, relative_path: &str) -> Result<(), AppError> {
        let path = self.resolve(job_id, relative_path).await?;
        fs::remove_file(path).await.map_err(failed("remove file"))
    }

    async fn resolve(&self, job_id: Uuid, relative_path: &str) -> Result<PathBuf, AppError> {
        let relative = Path::new(relative_path);
        let plain = !relative_path.is_empty()
            && relative
                .components()
                .all(|part| matches!(part, Component::Normal(_)));
        if !plain {
            return Err(AppError::Internal("storage path rejected".into()));
        }
        let workspace = self.workspace(job_id);
        let path = workspace.join(relative);
        let metadata = fs::symlink_metadata(&path)
            .await
            .map_err(failed("inspect file"))?;
        // Canonicalize mengikuti symlink pada folder induk, sehingga pelarian terdeteksi.
        let real_root = fs::canonicalize(&self.root)
            .await
            .map_err(failed("resolve root"))?;
        let real_path = fs::canonicalize(&path)
            .await
            .map_err(failed("resolve file"))?;
        if !metadata.is_file() || real_path != real_root.join(job_id.to_string()).join(relative) {
            return Err(AppError::Internal("storage path rejected".into()));
        }
        Ok(real_path)
    }
}

/// Menghapus file saat dibuang, kecuali `keep` dipanggil. Mencakup koneksi yang terputus.
#[derive(Debug)]
struct TempPath(Option<PathBuf>);

impl TempPath {
    fn keep(mut self) {
        self.0 = None;
    }
}

impl Drop for TempPath {
    fn drop(&mut self) {
        if let Some(path) = &self.0
            && std::fs::remove_file(path).is_err()
        {
            tracing::warn!("temporary upload could not be removed; cleanup will retry");
        }
    }
}

/// Upload yang masih berjalan. `file` dideklarasikan sebelum `temp` agar tertutup lebih dulu.
#[derive(Debug)]
pub struct IncomingFile {
    file: Option<fs::File>,
    temp: TempPath,
    name: String,
    size: u64,
    max_bytes: u64,
}

impl IncomingFile {
    pub async fn write(&mut self, chunk: &[u8]) -> Result<(), AppError> {
        self.size += chunk.len() as u64;
        if self.size > self.max_bytes {
            return Err(AppError::FileTooLarge {
                max_bytes: self.max_bytes,
            });
        }
        match &mut self.file {
            Some(file) => file.write_all(chunk).await.map_err(failed("write upload")),
            None => Err(AppError::Internal("upload already closed".into())),
        }
    }

    pub async fn finish(mut self) -> Result<ReceivedFile, AppError> {
        if self.size == 0 {
            return Err(AppError::EmptyFile);
        }
        if let Some(mut file) = self.file.take() {
            file.flush().await.map_err(failed("flush upload"))?;
            // Menunggu handle benar-benar tertutup; Windows menolak rename file terbuka.
            drop(file.into_std().await);
        }
        Ok(ReceivedFile {
            temp: self.temp,
            name: self.name,
            size: self.size,
        })
    }
}

/// Upload lengkap yang belum divalidasi.
#[derive(Debug)]
pub struct ReceivedFile {
    temp: TempPath,
    name: String,
    size: u64,
}

impl ReceivedFile {
    pub fn path(&self) -> &Path {
        self.temp.0.as_deref().unwrap_or(Path::new(""))
    }

    pub fn size(&self) -> u64 {
        self.size
    }
}

/// File di folder input yang akan terhapus lagi bila pendaftarannya gagal.
#[derive(Debug)]
pub struct StoredFile {
    temp: TempPath,
    pub relative_path: String,
    pub internal_name: String,
}

impl StoredFile {
    pub fn keep(self) {
        self.temp.keep();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn storage() -> (JobStorage, Uuid) {
        let root = std::env::temp_dir().join(format!("pdf-studio-{}", Uuid::new_v4()));
        let storage = JobStorage::new(root);
        storage.prepare().await.unwrap();
        let job_id = Uuid::new_v4();
        storage.create_workspace(job_id).await.unwrap();
        (storage, job_id)
    }

    #[tokio::test]
    async fn abandoned_upload_leaves_nothing_behind() {
        let (storage, job_id) = storage().await;
        let mut upload = storage.begin_upload(job_id, 4).await.unwrap();
        upload.write(b"1234").await.unwrap();
        assert!(matches!(
            upload.write(b"5").await,
            Err(AppError::FileTooLarge { max_bytes: 4 })
        ));
        let upload = {
            drop(upload);
            storage.begin_upload(job_id, 4).await.unwrap()
        };
        assert!(matches!(upload.finish().await, Err(AppError::EmptyFile)));
        storage.discard_empty_workspace(job_id).await;
        assert_eq!(std::fs::read_dir(&storage.root).unwrap().count(), 0);
        std::fs::remove_dir(&storage.root).unwrap();
    }

    #[tokio::test]
    async fn paths_outside_the_job_are_rejected() {
        let (storage, job_id) = storage().await;
        std::fs::write(storage.root.join("rahasia"), b"x").unwrap();
        for path in [
            "../rahasia",
            "/etc/passwd",
            "",
            "input/../../rahasia",
            "input",
            "input/.",
        ] {
            assert!(storage.open(job_id, path).await.is_err(), "{path}");
        }
        assert!(storage.create_workspace(job_id).await.is_err());
        std::fs::remove_dir_all(&storage.root).unwrap();
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn symlinks_are_rejected() {
        let (storage, job_id) = storage().await;
        std::fs::write(storage.root.join("rahasia"), b"x").unwrap();
        let link = storage.workspace(job_id).join("input/link");
        std::os::unix::fs::symlink(storage.root.join("rahasia"), &link).unwrap();
        assert!(storage.open(job_id, "input/link").await.is_err());
        std::fs::remove_dir_all(&storage.root).unwrap();
    }
}
