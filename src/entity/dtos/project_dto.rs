use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

use crate::entity::dtos::filter_dto::FilterPaginationDto;

#[derive(Debug, Clone, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct CreateProjectDto {
    #[validate(length(min = 2, max = 150))]
    pub slug: String,

    #[validate(length(min = 2, max = 200))]
    pub title: String,

    #[validate(length(min = 2))]
    pub short_description: String,

    pub status: String,
    pub featured: bool,
    pub display_order: i32,
    pub full_description: Option<String>,
    pub role: Option<String>,
    pub challenge: Option<String>,
    pub solution: Option<String>,
    pub results: Option<String>,
    pub start_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,

    #[validate(url)]
    pub repository_url: Option<String>,

    #[validate(url)]
    pub live_url: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProjectDto {
    #[validate(length(min = 2, max = 150))]
    pub slug: String,

    #[validate(length(min = 2, max = 200))]
    pub title: String,

    #[validate(length(min = 2))]
    pub short_description: String,

    pub status: String,
    pub featured: bool,
    pub display_order: i32,
    pub full_description: Option<String>,
    pub role: Option<String>,
    pub challenge: Option<String>,
    pub solution: Option<String>,
    pub results: Option<String>,
    pub start_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,

    #[validate(url)]
    pub repository_url: Option<String>,

    #[validate(url)]
    pub live_url: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectFilterDto {
    pub search: Option<String>,
    pub status: Option<String>,
    pub featured: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectListQueryDto {
    #[serde(flatten)]
    pub pagination: FilterPaginationDto,

    #[serde(flatten)]
    pub filter: ProjectFilterDto,
}

#[derive(Debug, Clone)]
pub struct CreateProjectImageDto {
    pub file_path: String,
    pub file_name: String,
    pub alt_text: Option<String>,
    pub display_order: i32,
    pub is_cover: bool,
    pub file_size: i64,
    pub mime_type: String,
}

#[derive(Debug, Clone, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProjectImageDto {
    #[validate(length(max = 255))]
    pub alt_text: Option<String>,

    pub display_order: i32,
    pub is_cover: bool,
}

#[derive(Debug, Clone, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct CreateProjectVideoDto {
    #[validate(url)]
    pub url: String,

    #[validate(length(max = 200))]
    pub title: Option<String>,

    pub display_order: i32,
}

#[derive(Debug, Clone, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProjectVideoDto {
    #[validate(url)]
    pub url: String,

    #[validate(length(max = 200))]
    pub title: Option<String>,

    pub display_order: i32,
}

#[derive(Debug, Clone, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct CreateProjectLinkDto {
    #[validate(length(min = 1, max = 100))]
    pub label: String,

    #[validate(url)]
    pub url: String,

    #[validate(length(min = 1, max = 50))]
    pub link_type: String,

    pub display_order: i32,
}

#[derive(Debug, Clone, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProjectLinkDto {
    #[validate(length(min = 1, max = 100))]
    pub label: String,

    #[validate(url)]
    pub url: String,

    #[validate(length(min = 1, max = 50))]
    pub link_type: String,

    pub display_order: i32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddProjectSkillDto {
    pub skill_id: Uuid,
    pub display_order: i32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProjectSkillDto {
    pub display_order: i32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectDetailsDto {
    pub project: crate::entity::models::project::Project,
    pub images: Vec<crate::entity::models::project::ProjectImage>,
    pub videos: Vec<crate::entity::models::project::ProjectVideo>,
    pub links: Vec<crate::entity::models::project::ProjectLink>,
    pub skills: Vec<crate::entity::models::project::ProjectSkillDetails>,
}