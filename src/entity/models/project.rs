use chrono::{DateTime, NaiveDate, Utc};
use serde::Serialize;
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub id: Uuid,
    pub slug: String,
    pub status: String,
    pub featured: bool,
    pub display_order: i32,
    pub title: String,
    pub short_description: String,
    pub full_description: Option<String>,
    pub role: Option<String>,
    pub challenge: Option<String>,
    pub solution: Option<String>,
    pub results: Option<String>,
    pub start_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
    pub repository_url: Option<String>,
    pub live_url: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct ProjectImage {
    pub id: Uuid,
    pub project_id: Uuid,
    pub file_path: String,
    pub file_name: String,
    pub alt_text: Option<String>,
    pub display_order: i32,
    pub is_cover: bool,
    pub file_size: i64,
    pub mime_type: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct ProjectVideo {
    pub id: Uuid,
    pub project_id: Uuid,
    pub url: String,
    pub video_id: String,
    pub title: Option<String>,
    pub display_order: i32,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct ProjectLink {
    pub id: Uuid,
    pub project_id: Uuid,
    pub label: String,
    pub url: String,
    pub link_type: String,
    pub display_order: i32,
}

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct ProjectSkill {
    pub project_id: Uuid,
    pub skill_id: Uuid,
    pub display_order: i32,
}

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct ProjectSkillDetails {
    pub skill_id: Uuid,
    pub slug: String,
    pub name: String,
    pub category: Option<String>,
    pub icon_name: Option<String>,
    pub proficiency_level: Option<String>,
    pub display_order: i32,
}