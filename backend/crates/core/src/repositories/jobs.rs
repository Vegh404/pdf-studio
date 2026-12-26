use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::{
    cleanup::Retention,
    errors::AppError,
    models::{Job, JobFile},
};

/// Isi editan dan password dokumen disimpan sebagai file di workspace, bukan di database.
pub const PRIVATE_MIME: &str = "application/json";

pub async fn insert(
    pool: &PgPool,
    id: Uuid,
    token_hash: &[u8],
    tool_type: &str,
) -> Result<Job, AppError> {
    Ok(sqlx::query_as(
        "INSERT INTO processing_jobs (id, access_token_hash, tool_type) VALUES ($1, $2, $3)
         RETURNING id, tool_type, status, error_code, error_message, error_params, created_at, expires_at,
                   abandon_at AS deadline, clock_timestamp() AS server_time",
    )
    .bind(id)
    .bind(token_hash)
    .bind(tool_type)
    .fetch_one(pool)
    .await?)
}

pub async fn find_by_token(
    pool: &PgPool,
    id: Uuid,
    token_hash: &[u8],
) -> Result<Option<Job>, AppError> {
    Ok(sqlx::query_as(
        "SELECT j.id, tool_type, j.status, error_code, error_message, error_params, j.created_at,
                expires_at, COALESCE(expires_at, abandon_at) AS deadline,
                clock_timestamp() AS server_time, t.progress, t.report
         FROM processing_jobs j LEFT JOIN LATERAL (
             SELECT progress, report FROM job_tasks WHERE job_id = j.id
             ORDER BY created_at DESC LIMIT 1) t ON true
         WHERE j.id = $1 AND access_token_hash = $2",
    )
    .bind(id)
    .bind(token_hash)
    .fetch_optional(pool)
    .await?)
}

/// Mengunci job lalu membaca ulang. Waktu diambil di query kedua, setelah lock didapat,
/// supaya expiry tetap benar walaupun transaksi ini sempat menunggu.
pub async fn lock(tx: &mut PgConnection, id: Uuid) -> Result<Job, AppError> {
    sqlx::query("SELECT 1 FROM processing_jobs WHERE id = $1 FOR UPDATE")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    sqlx::query_as(
        "SELECT id, tool_type, status, error_code, error_message, error_params, created_at, expires_at,
                COALESCE(expires_at, abandon_at) AS deadline, clock_timestamp() AS server_time
         FROM processing_jobs WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(tx)
    .await?
    .ok_or(AppError::NotFound)
}

/// Expiry hanya ditetapkan oleh upload pertama; upload berikutnya tidak mengubahnya.
pub async fn mark_uploading(
    tx: &mut PgConnection,
    id: Uuid,
    retention: Retention,
) -> Result<Job, AppError> {
    Ok(sqlx::query_as(
        "UPDATE processing_jobs
         SET first_upload_at = COALESCE(first_upload_at, now()),
             expires_at = COALESCE(expires_at, now() + make_interval(mins => $2)),
             status = 'uploading'
         WHERE id = $1
         RETURNING id, tool_type, status, error_code, error_message, error_params, created_at, expires_at,
                   expires_at AS deadline, clock_timestamp() AS server_time",
    )
    .bind(id)
    .bind(retention.minutes() as i32)
    .fetch_one(tx)
    .await?)
}

pub async fn cancel(tx: &mut PgConnection, id: Uuid) -> Result<(), AppError> {
    // Hasil yang sudah ada tetap tercatat; pengguna hanya menghapus filenya lebih awal.
    sqlx::query(
        "UPDATE processing_jobs
         SET status = 'cancelled',
             outcome = CASE WHEN status IN ('completed', 'failed') THEN status ELSE 'cancelled' END
         WHERE id = $1",
    )
    .bind(id)
    .execute(tx)
    .await?;
    Ok(())
}

/// Jumlah file dengan peran ini, dan total ukuran semua unggahan.
pub async fn usage(
    tx: &mut PgConnection,
    job_id: Uuid,
    role: Role,
) -> Result<(i64, i64), AppError> {
    Ok(sqlx::query_as(
        "SELECT count(*) FILTER (WHERE file_role = $2),
                COALESCE(sum(size_bytes) FILTER (WHERE file_role IN ('input', 'intermediate')), 0)
                    ::bigint
         FROM job_files WHERE job_id = $1",
    )
    .bind(job_id)
    .bind(role)
    .fetch_one(tx)
    .await?)
}

/// Peran file yang dikirim pengguna.
#[derive(Debug, Clone, Copy, PartialEq, Eq, sqlx::Type)]
#[sqlx(type_name = "text", rename_all = "lowercase")]
pub enum Role {
    Input,
    /// Bahan editor: gambar sisipan dan isi editan. Tidak tampil di daftar file.
    Intermediate,
}

pub struct NewInput<'a> {
    pub role: Role,
    pub original_name: &'a str,
    pub internal_name: &'a str,
    pub relative_path: &'a str,
    pub mime_type: &'a str,
    pub size_bytes: i64,
}

pub async fn insert_input(
    tx: &mut PgConnection,
    job_id: Uuid,
    file: NewInput<'_>,
) -> Result<JobFile, AppError> {
    Ok(sqlx::query_as(
        "INSERT INTO job_files (job_id, original_name, internal_name, relative_path, mime_type,
                                size_bytes, sort_order, file_role, expires_at)
         SELECT id, $2, $3, $4, $5, $6,
                (SELECT COALESCE(max(sort_order) + 1, 0) FROM job_files WHERE job_id = $1),
                $7, expires_at
         FROM processing_jobs WHERE id = $1
         RETURNING id, original_name, relative_path, mime_type, size_bytes, page_count, file_role,
                created_at",
    )
    .bind(job_id)
    .bind(file.original_name)
    .bind(file.internal_name)
    .bind(file.relative_path)
    .bind(file.mime_type)
    .bind(file.size_bytes)
    .bind(file.role)
    .fetch_one(tx)
    .await?)
}

/// Hanya file yang boleh dilihat pengguna; file kerja internal tidak termasuk.
pub async fn list_files(pool: &PgPool, job_id: Uuid) -> Result<Vec<JobFile>, AppError> {
    Ok(sqlx::query_as(
        "SELECT id, original_name, relative_path, mime_type, size_bytes, page_count, file_role,
                created_at
         FROM job_files
         WHERE job_id = $1 AND file_role IN ('input', 'output', 'archive')
           AND status IN ('received', 'ready')
         ORDER BY file_role, sort_order",
    )
    .bind(job_id)
    .fetch_all(pool)
    .await?)
}

pub async fn find_file(
    pool: &PgPool,
    job_id: Uuid,
    file_id: Uuid,
) -> Result<Option<JobFile>, AppError> {
    Ok(sqlx::query_as(
        "SELECT id, original_name, relative_path, mime_type, size_bytes, page_count, file_role,
                created_at
         FROM job_files
         WHERE job_id = $1 AND id = $2 AND file_role IN ('input', 'output', 'archive')
           AND status IN ('received', 'ready')",
    )
    .bind(job_id)
    .bind(file_id)
    .fetch_optional(pool)
    .await?)
}

pub async fn inputs(tx: &mut PgConnection, job_id: Uuid) -> Result<Vec<JobFile>, AppError> {
    Ok(sqlx::query_as(
        "SELECT id, original_name, relative_path, mime_type, size_bytes, page_count, file_role,
                created_at
         FROM job_files WHERE job_id = $1 AND file_role = 'input' ORDER BY sort_order",
    )
    .bind(job_id)
    .fetch_all(tx)
    .await?)
}

/// Bahan editor milik job: gambar sisipan dan isi editan.
pub async fn materials(tx: &mut PgConnection, job_id: Uuid) -> Result<Vec<JobFile>, AppError> {
    Ok(sqlx::query_as(
        "SELECT id, original_name, relative_path, mime_type, size_bytes, page_count, file_role,
                created_at
         FROM job_files WHERE job_id = $1 AND file_role = 'intermediate'",
    )
    .bind(job_id)
    .fetch_all(tx)
    .await?)
}

/// `order` berisi semua file input dalam urutan baru.
pub async fn reorder_inputs(
    tx: &mut PgConnection,
    job_id: Uuid,
    order: &[Uuid],
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE job_files f SET sort_order = o.position
         FROM unnest($2::uuid[]) WITH ORDINALITY AS o (id, position)
         WHERE f.job_id = $1 AND f.id = o.id AND f.file_role = 'input'",
    )
    .bind(job_id)
    .bind(order)
    .execute(tx)
    .await?;
    Ok(())
}

pub async fn set_page_count(pool: &PgPool, file_id: Uuid, pages: u32) -> Result<(), AppError> {
    sqlx::query("UPDATE job_files SET page_count = $2 WHERE id = $1")
        .bind(file_id)
        .bind(pages as i32)
        .execute(pool)
        .await?;
    Ok(())
}

/// Menghapus catatan hasil dan isi editan dari proses sebelumnya, lalu mengembalikan path filenya.
pub async fn delete_results(tx: &mut PgConnection, job_id: Uuid) -> Result<Vec<String>, AppError> {
    Ok(sqlx::query_scalar(
        "DELETE FROM job_files
         WHERE job_id = $1 AND (file_role IN ('output', 'archive')
                                OR (file_role = 'intermediate' AND mime_type = $2))
         RETURNING relative_path",
    )
    .bind(job_id)
    .bind(PRIVATE_MIME)
    .fetch_all(tx)
    .await?)
}

/// Mengembalikan path file yang baris metadatanya dihapus.
pub async fn delete_private(tx: &mut PgConnection, job_id: Uuid) -> Result<Vec<String>, AppError> {
    Ok(sqlx::query_scalar(
        "DELETE FROM job_files
         WHERE job_id = $1 AND file_role = 'intermediate' AND mime_type = $2
         RETURNING relative_path",
    )
    .bind(job_id)
    .bind(PRIVATE_MIME)
    .fetch_all(tx)
    .await?)
}

/// Mengembalikan path file yang baris metadatanya dihapus.
pub async fn delete_input(
    tx: &mut PgConnection,
    job_id: Uuid,
    file_id: Uuid,
) -> Result<Option<String>, AppError> {
    Ok(sqlx::query_scalar(
        "DELETE FROM job_files WHERE job_id = $1 AND id = $2 AND file_role = 'input'
         RETURNING relative_path",
    )
    .bind(job_id)
    .bind(file_id)
    .fetch_optional(tx)
    .await?)
}

/// `message` harus teks tetap tanpa nama file atau data pengguna.
pub async fn record_event(
    tx: &mut PgConnection,
    job_id: Uuid,
    event_type: &'static str,
    message: &'static str,
    metadata: serde_json::Value,
) -> Result<(), AppError> {
    sqlx::query(
        "INSERT INTO processing_events (job_id, event_type, message, metadata)
         VALUES ($1, $2, $3, $4)",
    )
    .bind(job_id)
    .bind(event_type)
    .bind(message)
    .bind(metadata)
    .execute(tx)
    .await?;
    Ok(())
}
