//! Tipe domain yang dipakai lintas modul.

use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ToolCategory {
    Convert,
    Organize,
    Optimize,
    Edit,
    Ocr,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ToolStatus {
    Available,
    ComingSoon,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Tool {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub category: ToolCategory,
    pub status: ToolStatus,
}
