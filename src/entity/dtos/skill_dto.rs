use serde::Deserialize;
use validator::Validate;

use crate::entity::dtos::filter_dto::FilterPaginationDto;

#[derive(Debug, Clone, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct CreateSkillDto {
    #[validate(length(
        min = 2,
        max = 100,
        message = "Slug must be between 2 and 100 characters"
    ))]
    pub slug: String,

    #[validate(length(
        min = 2,
        max = 100,
        message = "Name must be between 2 and 100 characters"
    ))]
    pub name: String,

    pub category: Option<String>,
    pub icon_name: Option<String>,
    pub proficiency_level: Option<String>,
    pub display_order: i32,
    pub is_visible: bool,
}

#[derive(Debug, Clone, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSkillDto {
    #[validate(length(
        min = 2,
        max = 100,
        message = "Slug must be between 2 and 100 characters"
    ))]
    pub slug: String,

    #[validate(length(
        min = 2,
        max = 100,
        message = "Name must be between 2 and 100 characters"
    ))]
    pub name: String,

    pub category: Option<String>,
    pub icon_name: Option<String>,
    pub proficiency_level: Option<String>,
    pub display_order: i32,
    pub is_visible: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillFilterDto {
    pub search: Option<String>,
    pub category: Option<String>,
    pub is_visible: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillListQueryDto {
    #[serde(flatten)]
    pub pagination: FilterPaginationDto,

    #[serde(flatten)]
    pub filter: SkillFilterDto,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSkillVisibilityDto {
    pub is_visible: bool,
}