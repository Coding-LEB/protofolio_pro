use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use validator::Validate;
use crate::entity::dtos::filter_dto::FilterPaginationDto;

#[derive(Debug, Clone, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct CreateRoleDto {
    #[validate(length(
        min = 2,
        max = 100,
        message = "Role name must be between 2 and 100 characters"
    ))]
    pub name: String,

    pub description: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct UpdateRoleDto {
    #[validate(length(
        min = 2,
        max = 100,
        message = "Role name must be between 2 and 100 characters"
    ))]
    pub name: String,

    pub description: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoleFilterDto {
    pub search: Option<String>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct RolePermissionDto {
    pub permission_id: Uuid,
    pub permission_name: String,
    pub permission_description: Option<String>,
    pub enabled: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateRolePermissionDto {
    pub enabled: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoleListQueryDto {
    #[serde(flatten)]
    pub pagination: FilterPaginationDto,

    #[serde(flatten)]
    pub filter: RoleFilterDto,
}

