use std::path::Path;
use tokio::fs;
use validator::Validate;
use uuid::Uuid;

use crate::{
    config::db_client::DbClient,
    entity::{
        dtos::{
            filter_dto::FilterPaginationDto,
            user_dto::{
                ResetUserPasswordDto,
                UpdateUserDto,
                UpdateUserRoleDto,
                UpdateUserStatusDto,
                UserDto,
                UserFilterDto,
            },
        },
        responses::{
            app_error::AppError,
            general_response::GeneralResponse,
            pagination_response::PaginationResponse,
            response_message::ResponseMessage,
        },
    },
    repositories::user_repository::UserRepository,

    utils::password::hash_password,
};

pub struct UserService<'a> {
    db_client: &'a DbClient,
}

impl<'a> UserService<'a> {
    pub fn new(db_client: &'a DbClient) -> Self {
        Self { db_client }
    }

    pub async fn get_users(
        &self,
        pagination_filter: FilterPaginationDto,
        user_filter: UserFilterDto,
    ) -> Result<PaginationResponse<UserDto>, AppError> {
        self.db_client
            .get_users(pagination_filter, user_filter)
            .await
            .map_err(AppError::from)
    }

    pub async fn get_user_by_id(
        &self,
        user_id: Uuid,
    ) -> Result<UserDto, AppError> {
        let user = self
            .db_client
            .find_user_by_id(user_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found(
                    ResponseMessage::NotFound,
                )
            })?;

        Ok(UserDto::from(user))
    }

    pub async fn update_user(
        &self,
        user_id: Uuid,
        payload: UpdateUserDto,
    ) -> Result<GeneralResponse, AppError> {
        payload.validate().map_err(|_| {
            AppError::bad_request(
                ResponseMessage::BadRequest,
            )
        })?;

        let updated = self
            .db_client
            .update_user(user_id, payload)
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

    pub async fn update_user_role(
        &self,
        user_id: Uuid,
        payload: UpdateUserRoleDto,
    ) -> Result<GeneralResponse, AppError> {
        let updated = self
            .db_client
            .update_user_role(
                user_id,
                payload.role_id,
            )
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

    pub async fn update_user_status(
        &self,
        user_id: Uuid,
        payload: UpdateUserStatusDto,
    ) -> Result<GeneralResponse, AppError> {
        let updated = self
            .db_client
            .update_user_status(
                user_id,
                payload.is_active,
            )
            .await?;

        if !updated {
            return Err(AppError::not_found(
                ResponseMessage::NotFound,
            ));
        }

        Ok(GeneralResponse::success(
            ResponseMessage::ProcessComplete
        ))
    }

    pub async fn reset_user_password(
        &self,
        user_id: Uuid,
        payload: ResetUserPasswordDto,
    ) -> Result<GeneralResponse, AppError> {
        payload.validate().map_err(|_| {
            AppError::bad_request(
                ResponseMessage::BadRequest,
            )
        })?;

        if payload.new_password
            != payload.confirm_new_password
        {
            return Err(AppError::bad_request(
                ResponseMessage::BadRequest,
            ));
        }

        let password_hash =
            hash_password(&payload.new_password)?;

        let updated = self
            .db_client
            .reset_user_password(
                user_id,
                &password_hash,
            )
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

    pub async fn delete_user(
        &self,
        user_id: Uuid,
    ) -> Result<GeneralResponse, AppError> {
        let user = self
            .db_client
            .find_user_by_id(user_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found(
                    ResponseMessage::NotFound,
                )
            })?;

        let old_avatar = user.avatar.clone();

        let deleted = self
            .db_client
            .delete_user(user_id)
            .await?;

        if !deleted {
            return Err(AppError::not_found(
                ResponseMessage::NotFound,
            ));
        }

        if let Some(old_avatar_path) = old_avatar {
            if let Err(error) = fs::remove_file(Path::new(&old_avatar_path)).await
            {
                tracing::warn!("Failed to remove old avatar: {:?}",error);
            }
        }

        Ok(GeneralResponse::success(
            ResponseMessage::ProcessComplete,
        ))
    }

    pub async fn update_avatar(
        &self,
        user_id: Uuid,
        avatar_path: String,
    ) -> Result<GeneralResponse, AppError> {
        let user = self
            .db_client
            .find_user_by_id(user_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found(
                    ResponseMessage::NotFound,
                )
            })?;

        let old_avatar = user.avatar.clone();

        let updated = self
            .db_client
            .update_user_avatar(
                user_id,
                &avatar_path,
            )
            .await?;

        if !updated {
            let _ = fs::remove_file(Path::new(&avatar_path)).await;

            return Err(AppError::not_found(
                ResponseMessage::NotFound,
            ));
        }

        if let Some(old_avatar_path) = old_avatar {
            if old_avatar_path != avatar_path {
                if let Err(error) = fs::remove_file(Path::new(&old_avatar_path)).await
                {
                    tracing::warn!(
                    "Failed to remove old avatar: {:?}",
                    error
                );
                }
            }
        }

        Ok(GeneralResponse::success(
            ResponseMessage::ProcessComplete,
        ))
    }
}