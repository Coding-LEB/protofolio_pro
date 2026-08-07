use validator::Validate;
use uuid::Uuid;

use crate::{
    config::db_client::DbClient,
    entity::{
        dtos::{
            filter_dto::FilterPaginationDto,
            skill_dto::{
                CreateSkillDto,
                SkillFilterDto,
                UpdateSkillDto,
            },
        },
        models::skill::Skill,
        responses::{
            app_error::AppError,
            general_response::GeneralResponse,
            pagination_response::PaginationResponse,
            response_message::ResponseMessage,
        },
    },
    repositories::skill_repository::SkillRepository,
};

pub struct SkillService<'a> {
    db_client: &'a DbClient,
}

impl<'a> SkillService<'a> {
    pub fn new(db_client: &'a DbClient) -> Self {
        Self { db_client }
    }

    pub async fn create_skill(
        &self,
        payload: CreateSkillDto,
    ) -> Result<GeneralResponse, AppError> {
        payload
            .validate()
            .map_err(|_| AppError::bad_request(ResponseMessage::BadRequest))?;

        let skill_id = self.db_client.create_skill(payload).await?;

        Ok(GeneralResponse::created(format!(
            "Skill created successfully: {skill_id}"
        )))
    }

    pub async fn get_skills(
        &self,
        pagination_filter: FilterPaginationDto,
        skill_filter: SkillFilterDto,
    ) -> Result<PaginationResponse<Skill>, AppError> {
        Ok(self
            .db_client
            .get_skills(pagination_filter, skill_filter)
            .await?)
    }

    pub async fn get_skill_by_id(
        &self,
        skill_id: Uuid,
    ) -> Result<Skill, AppError> {
        self.db_client
            .get_skill_by_id(skill_id)
            .await?
            .ok_or_else(|| AppError::not_found(ResponseMessage::NotFound))
    }

    pub async fn update_skill(
        &self,
        skill_id: Uuid,
        payload: UpdateSkillDto,
    ) -> Result<GeneralResponse, AppError> {
        payload
            .validate()
            .map_err(|_| AppError::bad_request(ResponseMessage::BadRequest))?;

        let updated = self
            .db_client
            .update_skill(skill_id, payload)
            .await?;

        if !updated {
            return Err(AppError::not_found(ResponseMessage::NotFound));
        }

        Ok(GeneralResponse::success(
            ResponseMessage::ProcessComplete,
        ))
    }

    pub async fn update_skill_visibility(
        &self,
        skill_id: Uuid,
        is_visible: bool,
    ) -> Result<GeneralResponse, AppError> {
        let updated = self
            .db_client
            .update_skill_visibility(skill_id, is_visible)
            .await?;

        if !updated {
            return Err(AppError::not_found(ResponseMessage::NotFound));
        }

        Ok(GeneralResponse::success(
            ResponseMessage::ProcessComplete,
        ))
    }

    pub async fn delete_skill(
        &self,
        skill_id: Uuid,
    ) -> Result<GeneralResponse, AppError> {
        let deleted = self
            .db_client
            .delete_skill(skill_id)
            .await?;

        if !deleted {
            return Err(AppError::not_found(ResponseMessage::NotFound));
        }

        Ok(GeneralResponse::success(
            ResponseMessage::ProcessComplete,
        ))
    }
}