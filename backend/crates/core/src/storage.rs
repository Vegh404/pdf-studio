//! Storage privat untuk file job. Semua path dibentuk dari UUID, bukan masukan pengguna.

use std::{
    io,
    path::{Component, Path, PathBuf},
    time::Duration,
};

use tokio::{fs, io::AsyncWriteExt};
use uuid::Uuid;

use crate::errors::AppError;

const INCOMING_DIR: &str = "incoming";
const INPUT_DIR: &str = "input";
const WORK_DIR: &str = "work";
const OUTPUT_DIR: &str = "output";
const WORKSPACE_DIRS: [&str; 4] = [INCOMING_DIR, INPUT_DIR, WORK_DIR, OUTPUT_DIR];
/// Penanda bahwa root adalah storage yang benar, bukan mount point yang sedang kosong.
const ROOT_MARKER: &str = ".pdf-studio-storage";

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
        fs::remove_file(&probe)
            .await
            .map_err(failed("write root"))?;
        fs::write(self.root.join(ROOT_MARKER), b"")
            .await
            .map_err(failed("mark root"))
    }

    /// Menyisakan ruang supaya disk yang penuh tidak ikut menjatuhkan database.
    pub async fn ensure_space(&self, min_free_bytes: u64) -> Result<(), AppError> {
        let root = self.root.clone();
        let free = tokio::task::spawn_blocking(move || fs4::available_space(root))
            .await
            .map_err(|_| AppError::Internal("free space check panicked".into()))?
            .map_err(failed("measure free space"))?;
        if free < min_free_bytes {
            tracing::error!(
                alert = "storage_almost_full",
                free_mb = free / (1024 * 1024)
            );
            return Err(AppError::StorageFull);
        }
        Ok(())
    }

    /// Tanpa pemeriksaan ini, volume yang lepas akan terlihat seperti file yang sudah terhapus.
    pub async fn verify(&self) -> Result<(), AppError> {
        let marker = fs::symlink_metadata(self.root.join(ROOT_MARKER))
            .await
            .map_err(failed("verify root"))?;
        if marker.is_file() {
            Ok(())
        } else {
            Err(AppError::Internal("storage root marker is invalid".into()))
        }
    }

    fn workspace(&self, job_id: Uuid) -> PathBuf {
        self.root.join(job_id.to_string())
    }

    /// Satu-satunya tempat folder job dibuat. Penulis lain tidak boleh membuatnya kembali.
    pub async fn create_workspace(&self, job_id: Uuid) -> Result<(), AppError> {
        let workspace = self.workspace(job_id);
        let children = WORKSPACE_DIRS.map(|name| workspace.join(name));
        for directory in std::iter::once(workspace).chain(children) {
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
        let children = WORKSPACE_DIRS.map(|name| workspace.join(name));
        for directory in children.into_iter().chain([workspace]) {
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

    /// Path file input untuk dibaca engine, setelah lokasinya dipastikan aman.
    pub async fn locate(&self, job_id: Uuid, relative_path: &str) -> Result<PathBuf, AppError> {
        self.resolve(job_id, relative_path).await?;
        Ok(self.workspace(job_id).join(relative_path))
    }

    /// Area kerja untuk satu proses. Isinya terhapus saat nilai ini dibuang.
    pub fn scratch(&self, job_id: Uuid) -> Scratch {
        Scratch {
            dir: self.workspace(job_id).join(WORK_DIR),
            prefix: Uuid::new_v4().simple().to_string(),
        }
    }

    /// Path baru di folder kerja untuk ditulis engine.
    pub fn work_path(&self, job_id: Uuid) -> PathBuf {
        self.workspace(job_id)
            .join(WORK_DIR)
            .join(Uuid::new_v4().simple().to_string())
    }

    /// Memindahkan hasil dari folder kerja ke folder output dan mengembalikan ukurannya.
    pub async fn accept_output(
        &self,
        job_id: Uuid,
        work_path: &Path,
    ) -> Result<(StoredFile, u64), AppError> {
        let name = work_path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("");
        let source = self.resolve(job_id, &format!("{WORK_DIR}/{name}")).await?;
        let size = fs::metadata(&source)
            .await
            .map_err(failed("inspect output"))?
            .len();
        if size == 0 {
            return Err(AppError::Internal("engine produced an empty file".into()));
        }
        let internal_name = Uuid::new_v4().simple().to_string();
        let target = self.workspace(job_id).join(OUTPUT_DIR).join(&internal_name);
        fs::rename(&source, &target)
            .await
            .map_err(failed("accept output"))?;
        let stored = StoredFile {
            temp: TempPath(Some(target)),
            relative_path: format!("{OUTPUT_DIR}/{internal_name}"),
            internal_name,
        };
        Ok((stored, size))
    }

    /// Menghapus seluruh workspace. `Ok` hanya setelah filesystem memastikan foldernya hilang.
    ///
    /// Path selalu `<root>/<uuid>`, dan `remove_dir_all` tidak mengikuti symlink, jadi tautan
    /// di dalam workspace ikut terhapus tanpa menyentuh tujuannya.
    pub async fn remove_workspace(&self, job_id: Uuid) -> Result<(), AppError> {
        self.verify().await?;
        let path = self.workspace(job_id);
        let removed = match fs::symlink_metadata(&path).await {
            Ok(metadata) if metadata.is_file() => fs::remove_file(&path).await,
            Ok(_) => fs::remove_dir_all(&path).await,
            Err(error) => Err(error),
        };
        match removed {
            Err(error) if error.kind() != io::ErrorKind::NotFound => {
                return Err(failed("remove workspace")(error));
            }
            _ => {}
        }
        match fs::symlink_metadata(&path).await {
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(failed("confirm removal")(error)),
            Ok(_) => Err(AppError::Internal(
                "storage remove workspace: still present".into(),
            )),
        }
    }

    /// Folder job di root yang terakhir berubah sebelum `older_than` yang lalu.
    /// Nama selain UUID diabaikan supaya file asing tidak pernah ikut terhapus.
    pub async fn stale_workspaces(&self, older_than: Duration) -> Result<Vec<Uuid>, AppError> {
        self.verify().await?;
        let mut entries = fs::read_dir(&self.root)
            .await
            .map_err(failed("list root"))?;
        let mut stale = Vec::new();
        while let Some(entry) = entries.next_entry().await.map_err(failed("list root"))? {
            let name = entry.file_name();
            let Some(id) = name.to_str().and_then(|name| {
                Uuid::parse_str(name)
                    .ok()
                    .filter(|id| id.to_string() == name)
            }) else {
                continue;
            };
            let Ok(metadata) = fs::symlink_metadata(entry.path()).await else {
                continue;
            };
            let age = metadata
                .modified()
                .ok()
                .and_then(|modified| modified.elapsed().ok());
            if age.is_some_and(|age| age >= older_than) {
                stale.push(id);
            }
        }
        Ok(stale)
    }

    /// Ukuran semua file sementara. File yang terhapus saat dihitung dilewati.
    pub async fn total_size(&self) -> Result<u64, AppError> {
        self.verify().await?;
        let root = self.root.clone();
        tokio::task::spawn_blocking(move || size_of(&root))
            .await
            .map_err(|_| AppError::Internal("storage size panicked".into()))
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

/// File perantara milik satu proses, ditandai awalan nama yang unik.
#[derive(Debug)]
pub struct Scratch {
    dir: PathBuf,
    prefix: String,
}

impl Scratch {
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// `name` adalah teks tetap dari kode, bukan masukan pengguna.
    pub fn path(&self, name: &str) -> PathBuf {
        self.dir.join(format!("{}-{name}", self.prefix))
    }

    /// File atau folder yang namanya diawali `name`, terurut menurut nama.
    pub fn list(&self, name: &str) -> io::Result<Vec<PathBuf>> {
        let start = format!("{}-{name}", self.prefix);
        let mut found = Vec::new();
        for entry in std::fs::read_dir(&self.dir)? {
            let entry = entry?;
            if entry
                .file_name()
                .to_str()
                .is_some_and(|n| n.starts_with(&start))
            {
                found.push(entry.path());
            }
        }
        found.sort();
        Ok(found)
    }

    /// Total ukuran semua file perantara saat ini.
    pub fn size(&self) -> u64 {
        self.list("")
            .unwrap_or_default()
            .iter()
            .map(|path| size_of(path))
            .sum()
    }
}

fn size_of(path: &Path) -> u64 {
    match std::fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_dir() => std::fs::read_dir(path)
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
            .map(|entry| size_of(&entry.path()))
            .sum(),
        Ok(metadata) => metadata.len(),
        Err(_) => 0,
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        for path in self.list("").unwrap_or_default() {
            let removed = if path.is_dir() {
                std::fs::remove_dir_all(path)
            } else {
                std::fs::remove_file(path)
            };
            if removed.is_err() {
                tracing::warn!("intermediate file could not be removed; cleanup will retry");
            }
        }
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
        let left: Vec<_> = std::fs::read_dir(&storage.root).unwrap().collect();
        assert_eq!(left.len(), 1, "hanya penanda root");
        std::fs::remove_dir_all(&storage.root).unwrap();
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

    /// Tautan ke folder: junction di Windows (tanpa hak admin), symlink di Unix.
    fn link_dir(target: &Path, link: &Path) {
        #[cfg(unix)]
        std::os::unix::fs::symlink(target, link).unwrap();
        #[cfg(windows)]
        assert!(
            std::process::Command::new("cmd")
                .args(["/C", "mklink", "/J"])
                .args([link, target])
                .output()
                .unwrap()
                .status
                .success()
        );
    }

    #[tokio::test]
    async fn removal_never_follows_links() {
        let (storage, job_id) = storage().await;
        let outside = std::env::temp_dir().join(format!("pdf-studio-luar-{}", Uuid::new_v4()));
        std::fs::create_dir(&outside).unwrap();
        std::fs::write(outside.join("penting"), b"x").unwrap();

        let input = storage.workspace(job_id).join(INPUT_DIR);
        link_dir(&outside, &input.join("tautan"));
        assert!(storage.open(job_id, "input/tautan/penting").await.is_err());
        std::fs::write(input.join("a"), b"x").unwrap();
        storage.remove_workspace(job_id).await.unwrap();
        assert!(!storage.workspace(job_id).exists());

        // Workspace yang seluruhnya diganti tautan.
        let replaced = Uuid::new_v4();
        link_dir(&outside, &storage.workspace(replaced));
        storage.remove_workspace(replaced).await.unwrap();
        assert!(std::fs::symlink_metadata(storage.workspace(replaced)).is_err());

        assert_eq!(std::fs::read(outside.join("penting")).unwrap(), b"x");
        std::fs::remove_dir_all(&outside).unwrap();
        std::fs::remove_dir_all(&storage.root).unwrap();
    }

    #[tokio::test]
    async fn missing_volume_is_not_mistaken_for_success() {
        let (storage, job_id) = storage().await;
        std::fs::remove_file(storage.root.join(ROOT_MARKER)).unwrap();
        assert!(storage.remove_workspace(job_id).await.is_err());
        assert!(storage.stale_workspaces(Duration::ZERO).await.is_err());
        assert!(storage.workspace(job_id).exists());
        std::fs::remove_dir_all(&storage.root).unwrap();
    }

    #[tokio::test]
    async fn only_old_job_folders_count_as_stale() {
        let (storage, job_id) = storage().await;
        std::fs::create_dir(storage.root.join("folder-lain")).unwrap();
        let hour = Duration::from_secs(3600);
        assert!(storage.stale_workspaces(hour).await.unwrap().is_empty());
        let all = storage.stale_workspaces(Duration::ZERO).await.unwrap();
        assert_eq!(all, [job_id]);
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
