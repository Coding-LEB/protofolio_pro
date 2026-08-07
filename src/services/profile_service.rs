use std::path::Path;
use tokio::fs;
use validator::Validate;

use crate::{
    config::db_client::DbClient,
    entity::{
        dtos::profile_dto::{CreateProfileDto, UpdateProfileDto},
        models::profile::Profile,
    },
    entity::responses::{
        app_error::AppError,
        general_response::GeneralResponse,
        response_message::ResponseMessage,
    },
    repositories::profile_repository::ProfileRepository,
};

pub struct ProfileService<'a> {
    pub db_client: &'a DbClient,
}

impl<'a> ProfileService<'a> {
    pub fn new(db_client: &'a DbClient) -> Self {
        Self { db_client }
    }

    pub async fn create_profile(
        &self,
        payload: CreateProfileDto,
    ) -> Result<GeneralResponse, AppError> {
        payload
            .validate()
            .map_err(|_| AppError::bad_request(ResponseMessage::BadRequest))?;

        let profile_id = self.db_client.create_profile(payload).await?;

        let profile_id = profile_id.ok_or_else(|| {
            AppError::conflict(ResponseMessage::UniqueConstraintViolation)
        })?;

        Ok(GeneralResponse::created(format!(
            "Profile created successfully: {profile_id}"
        )))
    }

    pub async fn get_profile(
        &self,
    ) -> Result<Profile, AppError> {
        let profile = self
            .db_client
            .get_profile()
            .await?
            .ok_or_else(|| AppError::not_found(ResponseMessage::NotFound))?;

        Ok(profile)
    }

    pub async fn update_profile(
        &self,
        payload: UpdateProfileDto,
    ) -> Result<GeneralResponse, AppError> {
        payload
            .validate()
            .map_err(|_| AppError::bad_request(ResponseMessage::BadRequest))?;

        let updated = self
            .db_client
            .update_profile(payload)
            .await?;

        if !updated {
            return Err(AppError::not_found(ResponseMessage::NotFound));
        }

        Ok(GeneralResponse::success(
            ResponseMessage::ProcessComplete,
        ))
    }

    pub async fn update_avatar(
        &self,
        avatar_path: String,
    ) -> Result<GeneralResponse, AppError> {
        let profile = self
            .db_client
            .get_profile()
            .await?
            .ok_or_else(|| AppError::not_found(ResponseMessage::NotFound))?;

        let old_avatar = profile.avatar_path.clone();

        let updated = self
            .db_client
            .update_avatar_path(&avatar_path)
            .await?;

        if !updated {
            let _ = fs::remove_file(Path::new(&avatar_path)).await;

            return Err(AppError::not_found(ResponseMessage::NotFound));
        }

        if let Some(old_path) = old_avatar {
            if old_path != avatar_path {
                if let Err(error) = fs::remove_file(Path::new(&old_path)).await {
                    tracing::warn!("Failed to remove old profile avatar: {:?}", error);
                }
            }
        }

        Ok(GeneralResponse::success(
            ResponseMessage::ProcessComplete,
        ))
    }

    pub async fn update_cover_image(
        &self,
        cover_path: String,
    ) -> Result<GeneralResponse, AppError> {
        let profile = self
            .db_client
            .get_profile()
            .await?
            .ok_or_else(|| AppError::not_found(ResponseMessage::NotFound))?;

        let old_cover = profile.cover_image_path.clone();

        let updated = self
            .db_client
            .update_cover_image_path(&cover_path)
            .await?;

        if !updated {
            let _ = fs::remove_file(Path::new(&cover_path)).await;

            return Err(AppError::not_found(ResponseMessage::NotFound));
        }

        if let Some(old_path) = old_cover {
            if old_path != cover_path {
                if let Err(error) = fs::remove_file(Path::new(&old_path)).await {
                    tracing::warn!("Failed to remove old profile cover: {:?}", error);
                }
            }
        }

        Ok(GeneralResponse::success(
            ResponseMessage::ProcessComplete,
        ))
    }
}