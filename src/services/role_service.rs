use uuid::Uuid;
use validator::Validate;

use crate::{
    config::db_client::DbClient,
    entity::{
        dtos::{
            filter_dto::FilterPaginationDto,
            role_dto::{
                CreateRoleDto,
                RoleFilterDto,
                RolePermissionDto,
                UpdateRoleDto,
                UpdateRolePermissionDto,
            },
        },
        responses::{
            app_error::AppError,
            general_response::GeneralResponse,
            pagination_response::PaginationResponse,
            response_message::ResponseMessage,
        },
        models::role::Role,
    },
    repositories::role_repository::RoleRepository,
};

pub struct RoleService<'a> {
    db_client: &'a DbClient,
}

impl<'a> RoleService<'a> {
    pub fn new(db_client: &'a DbClient) -> Self {
        Self { db_client }
    }

    pub async fn create_role(
        &self,
        payload: CreateRoleDto,
    ) -> Result<Uuid, AppError> {
        payload.validate().map_err(|_| {
            AppError::bad_request(ResponseMessage::BadRequest)
        })?;

        self.db_client
            .create_role(payload)
            .await
            .map_err(AppError::from)
    }

    pub async fn get_roles(
        &self,
        pagination: FilterPaginationDto,
        filter: RoleFilterDto,
    ) -> Result<PaginationResponse<Role>, AppError> {
        self.db_client
            .get_roles(pagination, filter)
            .await
            .map_err(AppError::from)
    }

    pub async fn get_role_by_id(
        &self,
        role_id: Uuid,
    ) -> Result<Role, AppError> {
        self.db_client
            .get_role_by_id(role_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found(ResponseMessage::NotFound)
            })
    }

    pub async fn update_role(
        &self,
        role_id: Uuid,
        payload: UpdateRoleDto,
    ) -> Result<GeneralResponse, AppError> {
        payload.validate().map_err(|_| {
            AppError::bad_request(ResponseMessage::BadRequest)
        })?;

        let updated = self
            .db_client
            .update_role(role_id, payload)
            .await?;

        if !updated {
            return Err(AppError::not_found(
                ResponseMessage::NotFound,
            ));
        }

        Ok(GeneralResponse::success(
            ResponseMessage::ProcessComplete,
        ))
    }

    pub async fn delete_role(
        &self,
        role_id: Uuid,
    ) -> Result<GeneralResponse, AppError> {
        let deleted = self
            .db_client
            .delete_role(role_id)
            .await?;

        if !deleted {
            return Err(AppError::not_found(
                ResponseMessage::NotFound,
            ));
        }

        Ok(GeneralResponse::success(
            ResponseMessage::ProcessComplete,
        ))
    }

    pub async fn get_role_permissions(
        &self,
        role_id: Uuid,
    ) -> Result<Vec<RolePermissionDto>, AppError> {
        self.get_role_by_id(role_id).await?;

        self.db_client
            .get_role_permissions(role_id)
            .await
            .map_err(AppError::from)
    }

    pub async fn update_role_permission(
        &self,
        role_id: Uuid,
        permission_id: Uuid,
        payload: UpdateRolePermissionDto,
    ) -> Result<GeneralResponse, AppError> {
        self.get_role_by_id(role_id).await?;

        let permissions = self
            .db_client
            .get_role_permissions(role_id)
            .await?;

        let permission_exists = permissions
            .iter()
            .any(|permission| {
                permission.permission_id == permission_id
            });

        if !permission_exists {
            return Err(AppError::not_found(
                ResponseMessage::NotFound,
            ));
        }

        self.db_client
            .update_role_permission(
                role_id,
                permission_id,
                payload,
            )
            .await?;

        Ok(GeneralResponse::success(
            ResponseMessage::ProcessComplete,
        ))
    }
}