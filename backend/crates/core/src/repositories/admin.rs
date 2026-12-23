use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::{FromRow, PgConnection, PgPool};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::errors::AppError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema, sqlx::Type)]
#[serde(rename_all = "lowercase")]
#[sqlx(type_name = "text", rename_all = "lowercase")]
pub enum AdminRole {
    Admin,
    /// Hanya boleh melihat.
    Viewer,
}

#[derive(FromRow)]
pub struct Account {
    pub id: Uuid,
    pub password_hash: String,
}

/// Admin yang sedang masuk.
#[derive(Debug, Clone, FromRow)]
pub struct Session {
    pub session_id: Uuid,
    pub user_id: Uuid,
    pub username: String,
    pub role: AdminRole,
    pub expires_at: DateTime<Utc>,
}

pub async fn find_account(pool: &PgPool, username: &str) -> Result<Option<Account>, AppError> {
    Ok(sqlx::query_as(
        "SELECT id, password_hash FROM admin_users
         WHERE lower(username) = lower($1) AND is_active",
    )
    .bind(username)
    .fetch_optional(pool)
    .await?)
}

/// Membuat akun, atau mengganti password dan perannya jika sudah ada.
pub async fn save_account(
    tx: &mut PgConnection,
    username: &str,
    password_hash: &str,
    role: AdminRole,
) -> Result<Uuid, AppError> {
    Ok(sqlx::query_scalar(
        "INSERT INTO admin_users (username, password_hash, role) VALUES ($1, $2, $3)
         ON CONFLICT (lower(username)) DO UPDATE
         SET password_hash = EXCLUDED.password_hash, role = EXCLUDED.role, is_active = true,
             updated_at = now()
         RETURNING id",
    )
    .bind(username)
    .bind(password_hash)
    .bind(role)
    .fetch_one(tx)
    .await?)
}

pub async fn set_password(
    tx: &mut PgConnection,
    user_id: Uuid,
    password_hash: &str,
) -> Result<(), AppError> {
    sqlx::query("UPDATE admin_users SET password_hash = $2, updated_at = now() WHERE id = $1")
        .bind(user_id)
        .bind(password_hash)
        .execute(tx)
        .await?;
    Ok(())
}

pub async fn open_session(
    tx: &mut PgConnection,
    user_id: Uuid,
    token_hash: &[u8],
    hours: i32,
) -> Result<(), AppError> {
    sqlx::query(
        "INSERT INTO admin_sessions (admin_user_id, token_hash, expires_at)
         VALUES ($1, $2, now() + make_interval(hours => $3))",
    )
    .bind(user_id)
    .bind(token_hash)
    .bind(hours)
    .execute(&mut *tx)
    .await?;
    sqlx::query("UPDATE admin_users SET last_login_at = now() WHERE id = $1")
        .bind(user_id)
        .execute(tx)
        .await?;
    Ok(())
}

pub async fn find_session(pool: &PgPool, token_hash: &[u8]) -> Result<Option<Session>, AppError> {
    Ok(sqlx::query_as(
        "SELECT s.id AS session_id, u.id AS user_id, u.username, u.role, s.expires_at
         FROM admin_sessions s JOIN admin_users u ON u.id = s.admin_user_id
         WHERE s.token_hash = $1 AND s.revoked_at IS NULL AND s.expires_at > now() AND u.is_active",
    )
    .bind(token_hash)
    .fetch_optional(pool)
    .await?)
}

pub async fn close_session(tx: &mut PgConnection, session_id: Uuid) -> Result<(), AppError> {
    sqlx::query("UPDATE admin_sessions SET revoked_at = now() WHERE id = $1")
        .bind(session_id)
        .execute(tx)
        .await?;
    Ok(())
}

/// Menutup semua sesi akun ini selain `keep`.
pub async fn close_sessions(
    tx: &mut PgConnection,
    user_id: Uuid,
    keep: Option<Uuid>,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE admin_sessions SET revoked_at = now()
         WHERE admin_user_id = $1 AND revoked_at IS NULL AND id IS DISTINCT FROM $2",
    )
    .bind(user_id)
    .bind(keep)
    .execute(tx)
    .await?;
    Ok(())
}

/// `metadata` tidak boleh memuat password, token, atau data pengguna.
pub async fn log(
    tx: &mut PgConnection,
    user_id: Uuid,
    action: &'static str,
    metadata: serde_json::Value,
) -> Result<(), AppError> {
    sqlx::query(
        "INSERT INTO admin_activity_logs (admin_user_id, action, metadata) VALUES ($1, $2, $3)",
    )
    .bind(user_id)
    .bind(action)
    .bind(metadata)
    .execute(tx)
    .await?;
    Ok(())
}

#[derive(Debug, FromRow, Serialize, ToSchema)]
pub struct Activity {
    pub id: i64,
    /// Kosong jika akunnya sudah dihapus.
    pub username: Option<String>,
    #[schema(example = "settings_changed")]
    pub action: String,
    #[schema(value_type = Object)]
    pub metadata: serde_json::Value,
    pub created_at: DateTime<Utc>,
}

pub async fn activity(
    pool: &PgPool,
    limit: i64,
    offset: i64,
) -> Result<(Vec<Activity>, i64), AppError> {
    let items = sqlx::query_as(
        "SELECT l.id, u.username, l.action, l.metadata, l.created_at
         FROM admin_activity_logs l LEFT JOIN admin_users u ON u.id = l.admin_user_id
         ORDER BY l.created_at DESC, l.id DESC LIMIT $1 OFFSET $2",
    )
    .bind(limit)
    .bind(offset)
    .fetch_all(pool)
    .await?;
    let total = sqlx::query_scalar("SELECT count(*) FROM admin_activity_logs")
        .fetch_one(pool)
        .await?;
    Ok((items, total))
}

pub async fn read_settings(
    executor: impl sqlx::PgExecutor<'_>,
) -> Result<Vec<(String, serde_json::Value)>, AppError> {
    Ok(sqlx::query_as("SELECT key, value FROM system_settings")
        .fetch_all(executor)
        .await?)
}

pub async fn write_setting(
    tx: &mut PgConnection,
    key: &str,
    value: serde_json::Value,
    user_id: Uuid,
) -> Result<(), AppError> {
    sqlx::query(
        "INSERT INTO system_settings (key, value, updated_by) VALUES ($1, $2, $3)
         ON CONFLICT (key) DO UPDATE
         SET value = EXCLUDED.value, updated_by = EXCLUDED.updated_by, updated_at = now()",
    )
    .bind(key)
    .bind(value)
    .bind(user_id)
    .execute(tx)
    .await?;
    Ok(())
}
