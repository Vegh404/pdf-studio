//! Siklus hidup job dan file input.

use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    auth::JobToken,
    cleanup::is_expired,
    config::Config,
    errors::AppError,
    formats::{self, FileFormat},
    language::Language,
    models::{Job, JobFile, Tool, ToolStatus},
    processing::{find_tool, options::ProcessOptions},
    repositories::{jobs as repo, tasks},
    storage::{JobStorage, ReceivedFile},
};

pub async fn create(
    pool: &PgPool,
    storage: &JobStorage,
    tool_id: &str,
) -> Result<(Job, JobToken), AppError> {
    let tool = find_tool(tool_id)
        .filter(|tool| tool.status != ToolStatus::ComingSoon)
        .ok_or(AppError::NotFound)?;
    let id = Uuid::new_v4();
    let token = JobToken::generate()?;
    storage.create_workspace(id).await?;
    match repo::insert(pool, id, &token.hash(), tool.id).await {
        Ok(job) => Ok((job, token)),
        Err(error) => {
            storage.discard_empty_workspace(id).await;
            Err(error)
        }
    }
}

/// Token salah dan job yang tidak ada sengaja tidak dibedakan.
pub async fn authorize(pool: &PgPool, id: Uuid, token: &JobToken) -> Result<Job, AppError> {
    let job = repo::find_by_token(pool, id, &token.hash())
        .await?
        .ok_or(AppError::NotFound)?;
    ensure_active(&job)?;
    Ok(job)
}

pub(crate) fn ensure_active(job: &Job) -> Result<(), AppError> {
    if is_expired(job.deadline, job.server_time)
        || matches!(job.status.as_str(), "expired" | "cleaning" | "cleaned")
    {
        return Err(AppError::JobExpired);
    }
    if job.status == "cancelled" {
        return Err(AppError::JobCancelled);
    }
    Ok(())
}

fn tool_of(job: &Job) -> Result<&'static Tool, AppError> {
    find_tool(&job.tool_type).ok_or_else(|| AppError::Internal("job has unknown tool".into()))
}

pub fn max_files(tool: &Tool, config: &Config) -> u32 {
    if tool.multiple {
        config.max_files_per_job
    } else {
        1
    }
}

/// Memvalidasi upload lalu mendaftarkannya. Jika gagal di langkah mana pun, file ikut terhapus.
pub async fn add_input(
    pool: &PgPool,
    storage: &JobStorage,
    config: &Config,
    job: &Job,
    upload: ReceivedFile,
    raw_name: &str,
    claimed_type: Option<String>,
) -> Result<(Job, JobFile), AppError> {
    let tool = tool_of(job)?;
    let name = formats::display_name(raw_name);
    let size = upload.size();
    let (upload, name, format) = identify(upload, name, claimed_type, tool.accepts).await?;

    let mut tx = pool.begin().await?;
    let locked = repo::lock(&mut tx, job.id).await?;
    ensure_active(&locked)?;
    if !locked.accepts_changes() {
        return Err(AppError::JobLocked);
    }
    let (count, total) = repo::input_usage(&mut tx, job.id).await?;
    let max = max_files(tool, config);
    if count >= i64::from(max) {
        return Err(AppError::TooManyFiles { max });
    }
    if total as u64 + size > config.max_job_bytes {
        return Err(AppError::JobTooLarge {
            max_bytes: config.max_job_bytes,
        });
    }

    let stored = storage.accept_upload(job.id, upload).await?;
    let updated = repo::mark_uploading(&mut tx, job.id, config.retention).await?;
    let file = repo::insert_input(
        &mut tx,
        job.id,
        repo::NewInput {
            original_name: &name,
            internal_name: &stored.internal_name,
            relative_path: &stored.relative_path,
            mime_type: format.mime(),
            size_bytes: size as i64,
        },
    )
    .await?;
    let details = json!({ "format": format, "size_bytes": size });
    repo::record_event(
        &mut tx,
        job.id,
        "file_uploaded",
        "File input diterima.",
        details,
    )
    .await?;
    tx.commit().await?;
    stored.keep();
    Ok((updated, file))
}

async fn identify(
    upload: ReceivedFile,
    name: String,
    claimed_type: Option<String>,
    accepted: &'static [FileFormat],
) -> Result<(ReceivedFile, String, FileFormat), AppError> {
    tokio::task::spawn_blocking(move || {
        let format = formats::identify(upload.path(), &name, claimed_type.as_deref(), accepted)?;
        Ok((upload, name, format))
    })
    .await
    .map_err(|_| AppError::Internal("file validation panicked".into()))?
}

pub async fn remove_input(
    pool: &PgPool,
    storage: &JobStorage,
    job_id: Uuid,
    file_id: Uuid,
) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    let job = repo::lock(&mut tx, job_id).await?;
    ensure_active(&job)?;
    if !job.accepts_changes() {
        return Err(AppError::JobLocked);
    }
    let path = repo::delete_input(&mut tx, job_id, file_id)
        .await?
        .ok_or(AppError::NotFound)?;
    repo::record_event(
        &mut tx,
        job_id,
        "file_removed",
        "File input dihapus.",
        json!({}),
    )
    .await?;
    tx.commit().await?;
    // Metadata sudah hilang, jadi file tidak bisa diakses walaupun penghapusan ini gagal.
    if let Err(error) = storage.remove(job_id, &path).await {
        tracing::warn!(%job_id, detail = %error, "file left for workspace cleanup");
    }
    Ok(())
}

/// Memasukkan job ke antrean. Hasil proses sebelumnya dihapus; masa simpan tidak berubah.
pub async fn start(
    pool: &PgPool,
    storage: &JobStorage,
    config: &Config,
    job_id: Uuid,
    options: &ProcessOptions,
    language: Language,
) -> Result<Job, AppError> {
    options.validate(config.max_pages_per_job)?;
    let mut tx = pool.begin().await?;
    let job = repo::lock(&mut tx, job_id).await?;
    ensure_active(&job)?;
    if !job.accepts_changes() {
        return Err(AppError::JobLocked);
    }
    if options.tool_id() != job.tool_type {
        return Err(AppError::InvalidOptions(
            "Pilihan ini bukan untuk tool yang sedang dipakai.",
        ));
    }
    let inputs = repo::inputs(&mut tx, job_id).await?;
    if inputs.is_empty() {
        return Err(AppError::NotEnoughFiles { min: 1 });
    }
    if let Some(file_ids) = options.file_order() {
        // Tanpa ID ganda (sudah divalidasi), panjang yang sama berarti daftarnya persis sama.
        if file_ids.len() != inputs.len() || !inputs.iter().all(|file| file_ids.contains(&file.id))
        {
            return Err(AppError::InvalidOptions(
                "Urutan file tidak sesuai dengan daftar file.",
            ));
        }
        repo::reorder_inputs(&mut tx, job_id, file_ids).await?;
    }
    let replaced = repo::delete_results(&mut tx, job_id).await?;
    let stored = serde_json::to_value(options)
        .map_err(|_| AppError::Internal("options cannot be stored".into()))?;
    tasks::enqueue(&mut tx, job_id, "process", &stored, language).await?;
    let details = json!({ "input_files": inputs.len() });
    repo::record_event(
        &mut tx,
        job_id,
        "process_requested",
        "Proses diminta.",
        details,
    )
    .await?;
    let job = repo::lock(&mut tx, job_id).await?;
    tx.commit().await?;
    for path in replaced {
        if let Err(error) = storage.remove(job_id, &path).await {
            tracing::warn!(%job_id, detail = %error, "file left for workspace cleanup");
        }
    }
    Ok(job)
}

/// Akses tertutup seketika. Penghapusan fisik dilakukan proses cleanup.
pub async fn cancel(pool: &PgPool, job_id: Uuid) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    ensure_active(&repo::lock(&mut tx, job_id).await?)?;
    repo::cancel(&mut tx, job_id).await?;
    repo::record_event(
        &mut tx,
        job_id,
        "job_cancelled",
        "Job dibatalkan pengguna.",
        json!({}),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}
