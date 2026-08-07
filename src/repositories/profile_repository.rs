use async_trait::async_trait;
use sqlx::Error as SqlxError;
use uuid::Uuid;

use crate::{
    entity::{
        dtos::profile_dto::{CreateProfileDto, UpdateProfileDto},
        models::profile::Profile,
    },
    config::db_client::DbClient,
};

#[async_trait]
pub trait ProfileRepository {
    async fn create_profile(
        &self,
        payload: CreateProfileDto,
    ) -> Result<Option<Uuid>, SqlxError>;

    async fn get_profile(&self) -> Result<Option<Profile>, SqlxError>;

    async fn update_profile(
        &self,
        payload: UpdateProfileDto,
    ) -> Result<bool, SqlxError>;

    async fn update_avatar_path(
        &self,
        avatar_path: &str,
    ) -> Result<bool, SqlxError>;

    async fn update_cover_image_path(
        &self,
        cover_path: &str,
    ) -> Result<bool, SqlxError>;
}

#[async_trait]
impl ProfileRepository for DbClient {
    async fn create_profile(
        &self,
        payload: CreateProfileDto,
    ) -> Result<Option<Uuid>, SqlxError> {
        let profile_id = sqlx::query_scalar!(
            r#"
                INSERT INTO profile (
                    profile_key,
                    email,
                    location,
                    full_name,
                    professional_title,
                    short_bio,
                    long_bio,
                    primary_cta_text,
                    secondary_cta_text,
                    availability_status
                )
                VALUES ('main', $1, $2, $3, $4, $5, $6, $7, $8, $9)
                ON CONFLICT (profile_key) DO NOTHING
                RETURNING id
            "#,
            payload.email,
            payload.location,
            payload.full_name,
            payload.professional_title,
            payload.short_bio,
            payload.long_bio,
            payload.primary_cta_text,
            payload.secondary_cta_text,
            payload.availability_status
        )
            .fetch_optional(&self.pool)
            .await?;

        Ok(profile_id)
    }

    async fn get_profile(&self) -> Result<Option<Profile>, SqlxError> {
        let profile = sqlx::query_as!(
            Profile,
            r#"
                SELECT
                    id,
                    profile_key,
                    avatar_path,
                    cover_image_path,
                    email,
                    location,
                    full_name,
                    professional_title,
                    short_bio,
                    long_bio,
                    primary_cta_text,
                    secondary_cta_text,
                    availability_status,
                    created_at,
                    updated_at
                FROM profile
                WHERE profile_key = 'main'
            "#,
        )
            .fetch_optional(&self.pool)
            .await?;

        Ok(profile)
    }

    async fn update_profile(&self, payload: UpdateProfileDto) -> Result<bool, SqlxError> {
        let result = sqlx::query!(
            r#"
                UPDATE profile
                SET
                    email = $1,
                    location = $2,
                    full_name = $3,
                    professional_title = $4,
                    short_bio = $5,
                    long_bio = $6,
                    primary_cta_text = $7,
                    secondary_cta_text = $8,
                    availability_status = $9,
                    updated_at = NOW()
                WHERE profile_key = 'main'
            "#,
            payload.email,
            payload.location,
            payload.full_name,
            payload.professional_title,
            payload.short_bio,
            payload.long_bio,
            payload.primary_cta_text,
            payload.secondary_cta_text,
            payload.availability_status,
        )
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    async fn update_avatar_path(
        &self,
        avatar_path: &str,
    ) -> Result<bool, SqlxError> {
        let result = sqlx::query(
            r#"
                UPDATE profile
                SET avatar_path = $1, updated_at = NOW()
                WHERE profile_key = 'main'
            "#,
        )
            .bind(avatar_path)
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    async fn update_cover_image_path(
        &self,
        cover_path: &str,
    ) -> Result<bool, SqlxError> {
        let result = sqlx::query(
            r#"
                UPDATE profile
                SET cover_image_path = $1, updated_at = NOW()
                WHERE profile_key = 'main'
            "#,
        )
            .bind(cover_path)
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }
}