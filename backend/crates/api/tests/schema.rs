//! Membuktikan bahwa database sendiri menegakkan aturan retensi.

use sqlx::PgPool;
use uuid::Uuid;

async fn insert_job(pool: &PgPool, retention: &str) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO processing_jobs (access_token_hash, tool_type, first_upload_at, expires_at)
         VALUES (decode(repeat('ab', 32), 'hex'), 'merge', now(), now() + $1::text::interval)
         RETURNING id",
    )
    .bind(retention)
    .fetch_one(pool)
    .await
}

#[sqlx::test(migrations = "../../migrations")]
async fn retention_is_capped_at_thirty_minutes(pool: PgPool) {
    assert!(insert_job(&pool, "30 minutes").await.is_ok());
    assert!(insert_job(&pool, "30 minutes 1 second").await.is_err());
}

#[sqlx::test(migrations = "../../migrations")]
async fn expiry_cannot_be_changed_or_cleared(pool: PgPool) {
    let id = insert_job(&pool, "10 minutes").await.unwrap();
    for sql in [
        "UPDATE processing_jobs SET expires_at = expires_at + interval '1 minute' WHERE id = $1",
        "UPDATE processing_jobs SET expires_at = NULL, first_upload_at = NULL WHERE id = $1",
        "UPDATE processing_jobs SET first_upload_at = first_upload_at + interval '1 minute' WHERE id = $1",
    ] {
        assert!(sqlx::query(sql).bind(id).execute(&pool).await.is_err());
    }
    let changed = sqlx::query("UPDATE processing_jobs SET status = 'queued' WHERE id = $1")
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(changed.rows_affected(), 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn files_must_inherit_job_expiry(pool: PgPool) {
    let id = insert_job(&pool, "30 minutes").await.unwrap();
    let insert = |offset: &'static str| {
        sqlx::query(
            "INSERT INTO job_files (job_id, original_name, internal_name, relative_path,
                                    mime_type, size_bytes, file_role, expires_at)
             SELECT id, 'a.pdf', 'x', $2, 'application/pdf', 1, 'input',
                    expires_at + $2::text::interval
             FROM processing_jobs WHERE id = $1",
        )
        .bind(id)
        .bind(offset)
        .execute(&pool)
    };
    assert!(insert("0 seconds").await.is_ok());
    assert!(insert("1 second").await.is_err());
}

#[sqlx::test(migrations = "../../migrations")]
async fn migrations_can_run_twice(pool: PgPool) {
    pdf_studio_core::database::migrate(&pool).await.unwrap();
}
