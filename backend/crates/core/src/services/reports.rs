//! Statistik pemakaian menurut hari di zona waktu server.

use std::collections::HashSet;

use chrono::{DateTime, Days, NaiveDate, NaiveTime, TimeDelta, Utc};
use serde::Serialize;
use sqlx::PgPool;
use utoipa::ToSchema;

use crate::{
    config::Config,
    errors::AppError,
    models::ToolCategory,
    processing::find_tool,
    repositories::reports::{self as repo, UsageRow},
};

pub const PUBLIC_DAYS: u32 = 7;

/// Awal hari ini, dalam UTC, untuk tanggal di zona waktu server.
pub fn start_of(day: NaiveDate, config: &Config) -> DateTime<Utc> {
    day.and_time(NaiveTime::MIN).and_utc() - TimeDelta::hours(i64::from(config.utc_offset_hours))
}

fn today(config: &Config) -> NaiveDate {
    (Utc::now() + TimeDelta::hours(i64::from(config.utc_offset_hours))).date_naive()
}

/// Sebanyak `count` hari terakhir termasuk hari ini, urut dari yang terlama.
fn last_days(config: &Config, count: u32) -> Vec<NaiveDate> {
    let today = today(config);
    (0..u64::from(count))
        .rev()
        .filter_map(|back| today.checked_sub_days(Days::new(back)))
        .collect()
}

pub fn since(config: &Config, days: u32) -> DateTime<Utc> {
    last_days(config, days)
        .first()
        .map_or_else(Utc::now, |day| start_of(*day, config))
}

fn total(rows: &[UsageRow], pick: impl Fn(&UsageRow) -> i64) -> i64 {
    rows.iter().map(pick).sum()
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct PublicStats {
    /// Setiap hari selalu ada, walaupun nol. Urut dari yang terlama.
    pub days: Vec<PublicDay>,
    /// File asli dari proses yang berhasil.
    pub files: i64,
    pub conversions: i64,
    pub edits: i64,
    /// 0 sampai 1. Kosong jika belum ada proses yang selesai.
    pub success_rate: Option<f64>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct PublicDay {
    pub date: NaiveDate,
    pub files: i64,
}

pub async fn public(pool: &PgPool, config: &Config) -> Result<PublicStats, AppError> {
    let since = since(config, PUBLIC_DAYS);
    let rows = repo::usage(pool, since, config.utc_offset_hours).await?;
    let category = |wanted: ToolCategory| {
        total(&rows, |row| match find_tool(&row.tool_type) {
            Some(tool) if tool.category == wanted => row.completed,
            _ => 0,
        })
    };
    let completed = total(&rows, |row| row.completed);
    let finished = completed + total(&rows, |row| row.failed);
    Ok(PublicStats {
        days: last_days(config, PUBLIC_DAYS)
            .into_iter()
            .map(|date| PublicDay {
                date,
                files: total(&rows, |row| if row.day == date { row.files } else { 0 }),
            })
            .collect(),
        files: total(&rows, |row| row.files),
        conversions: category(ToolCategory::Convert),
        edits: category(ToolCategory::Edit),
        success_rate: (finished > 0).then(|| completed as f64 / finished as f64),
    })
}

#[derive(Debug, Serialize, ToSchema)]
pub struct Usage {
    pub totals: Totals,
    pub days: Vec<Day>,
    /// Urut dari yang paling sering dipakai.
    pub tools: Vec<ToolUsage>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct Totals {
    pub jobs: i64,
    pub completed: i64,
    pub failed: i64,
    pub cancelled: i64,
    /// Habis waktunya sebelum selesai diproses.
    pub expired: i64,
    pub files: i64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct Day {
    pub date: NaiveDate,
    pub completed: i64,
    pub failed: i64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ToolUsage {
    pub tool: String,
    pub jobs: i64,
    pub completed: i64,
    pub failed: i64,
}

pub async fn usage(pool: &PgPool, config: &Config, days: u32) -> Result<Usage, AppError> {
    let rows = repo::usage(pool, since(config, days), config.utc_offset_hours).await?;
    let ids: HashSet<&str> = rows.iter().map(|row| row.tool_type.as_str()).collect();
    let mut tools: Vec<ToolUsage> = ids
        .into_iter()
        .map(|id| {
            let of = |pick: fn(&UsageRow) -> i64| {
                total(&rows, |row| if row.tool_type == id { pick(row) } else { 0 })
            };
            ToolUsage {
                tool: id.to_owned(),
                jobs: of(|row| row.jobs),
                completed: of(|row| row.completed),
                failed: of(|row| row.failed),
            }
        })
        .collect();
    tools.sort_by(|a, b| b.jobs.cmp(&a.jobs).then_with(|| a.tool.cmp(&b.tool)));
    Ok(Usage {
        totals: Totals {
            jobs: total(&rows, |row| row.jobs),
            completed: total(&rows, |row| row.completed),
            failed: total(&rows, |row| row.failed),
            cancelled: total(&rows, |row| row.cancelled),
            expired: total(&rows, |row| row.expired),
            files: total(&rows, |row| row.files),
        },
        days: last_days(config, days)
            .into_iter()
            .map(|date| {
                let of = |pick: fn(&UsageRow) -> i64| {
                    total(&rows, |row| if row.day == date { pick(row) } else { 0 })
                };
                Day {
                    date,
                    completed: of(|row| row.completed),
                    failed: of(|row| row.failed),
                }
            })
            .collect(),
        tools,
    })
}
