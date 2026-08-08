use std::path::Path;

use chrono::NaiveDate;
use tokio::fs;
use uuid::Uuid;
use validator::Validate;

use crate::{
    config::db_client::DbClient,
    entity::{
        dtos::{
            filter_dto::FilterPaginationDto,
            project_dto::{
                AddProjectSkillDto,
                CreateProjectDto,
                CreateProjectImageDto,
                CreateProjectLinkDto,
                CreateProjectVideoDto,
                ProjectDetailsDto,
                ProjectFilterDto,
                UpdateProjectDto,
                UpdateProjectImageDto,
                UpdateProjectLinkDto,
                UpdateProjectSkillDto,
                UpdateProjectVideoDto,
            },
        },
        models::project::{
            Project,
            ProjectImage,
            ProjectLink,
            ProjectSkillDetails,
            ProjectVideo,
        },
        responses::{
            app_error::AppError,
            general_response::GeneralResponse,
            pagination_response::PaginationResponse,
            response_message::ResponseMessage,
        },
    },
    repositories::{
        project_repository::ProjectRepository,
        skill_repository::SkillRepository,
    },
    utils::youtube::extract_youtube_video_id,
};

pub struct ProjectService<'a> {
    db_client: &'a DbClient,
}

impl<'a> ProjectService<'a> {
    pub fn new(db_client: &'a DbClient) -> Self {
        Self { db_client }
    }

    pub async fn create_project(
        &self,
        payload: CreateProjectDto,
    ) -> Result<GeneralResponse, AppError> {
        payload
            .validate()
            .map_err(|_| AppError::bad_request(ResponseMessage::BadRequest))?;

        validate_project_data(
            &payload.status,
            payload.start_date,
            payload.end_date,
        )?;

        let project_id = self
            .db_client
            .create_project(payload)
            .await?;

        Ok(GeneralResponse::created(format!(
            "Project created successfully: {project_id}"
        )))
    }

    pub async fn get_projects(
        &self,
        pagination_filter: FilterPaginationDto,
        project_filter: ProjectFilterDto,
    ) -> Result<PaginationResponse<Project>, AppError> {
        Ok(self
            .db_client
            .get_projects(
                pagination_filter,
                project_filter,
            )
            .await?)
    }

    pub async fn get_public_projects(
        &self,
        pagination_filter: FilterPaginationDto,
        mut project_filter: ProjectFilterDto,
    ) -> Result<PaginationResponse<Project>, AppError> {
        project_filter.status = Some("published".to_string());

        self.get_projects(
            pagination_filter,
            project_filter,
        )
            .await
    }

    pub async fn get_public_project_details(
        &self,
        project_id: Uuid,
    ) -> Result<ProjectDetailsDto, AppError> {
        let details = self
            .get_project_details(project_id)
            .await?;

        if details.project.status != "published" {
            return Err(AppError::not_found(
                ResponseMessage::NotFound,
            ));
        }

        Ok(details)
    }

    pub async fn get_project_by_id(
        &self,
        project_id: Uuid,
    ) -> Result<Project, AppError> {
        self.db_client
            .get_project_by_id(project_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found(
                    ResponseMessage::NotFound,
                )
            })
    }

    pub async fn get_project_details(
        &self,
        project_id: Uuid,
    ) -> Result<ProjectDetailsDto, AppError> {
        let project = self
            .get_project_by_id(project_id)
            .await?;

        let (images, videos, links, skills) = tokio::try_join!(
            self.db_client.get_project_images(project_id),
            self.db_client.get_project_videos(project_id),
            self.db_client.get_project_links(project_id),
            self.db_client.get_project_skills(project_id),
        )?;

        Ok(ProjectDetailsDto {
            project,
            images,
            videos,
            links,
            skills,
        })
    }

    pub async fn update_project(
        &self,
        project_id: Uuid,
        payload: UpdateProjectDto,
    ) -> Result<GeneralResponse, AppError> {
        payload
            .validate()
            .map_err(|_| AppError::bad_request(ResponseMessage::BadRequest))?;

        validate_project_data(
            &payload.status,
            payload.start_date,
            payload.end_date,
        )?;

        let updated = self
            .db_client
            .update_project(project_id, payload)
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

    pub async fn delete_project(
        &self,
        project_id: Uuid,
    ) -> Result<GeneralResponse, AppError> {
        self.get_project_by_id(project_id).await?;

        let images = self
            .db_client
            .get_project_images(project_id)
            .await?;

        let deleted = self
            .db_client
            .delete_project(project_id)
            .await?;

        if !deleted {
            return Err(AppError::not_found(
                ResponseMessage::NotFound,
            ));
        }

        for image in images {
            if let Err(error) = fs::remove_file(
                Path::new(&image.file_path),
            )
                .await
            {
                tracing::warn!(
                    "Failed to remove project image {:?}: {:?}",
                    image.file_path,
                    error
                );
            }
        }

        Ok(GeneralResponse::success(
            ResponseMessage::ProcessComplete,
        ))
    }

    pub async fn create_project_image(
        &self,
        project_id: Uuid,
        payload: CreateProjectImageDto,
    ) -> Result<GeneralResponse, AppError> {
        let file_path = payload.file_path.clone();

        if let Err(error) = self.get_project_by_id(project_id).await {
            let _ = fs::remove_file(Path::new(&file_path)).await;

            return Err(error);
        }

        let image_id = match self
            .db_client
            .create_project_image(project_id, payload)
            .await
        {
            Ok(image_id) => image_id,
            Err(error) => {
                let _ = fs::remove_file(
                    Path::new(&file_path),
                )
                    .await;

                return Err(error.into());
            }
        };

        Ok(GeneralResponse::created(format!(
            "Project image created successfully: {image_id}"
        )))
    }

    pub async fn get_project_images(
        &self,
        project_id: Uuid,
    ) -> Result<Vec<ProjectImage>, AppError> {
        self.get_project_by_id(project_id).await?;

        Ok(self
            .db_client
            .get_project_images(project_id)
            .await?)
    }

    pub async fn update_project_image(
        &self,
        project_id: Uuid,
        image_id: Uuid,
        payload: UpdateProjectImageDto,
    ) -> Result<GeneralResponse, AppError> {
        payload
            .validate()
            .map_err(|_| AppError::bad_request(ResponseMessage::BadRequest))?;

        let updated = self
            .db_client
            .update_project_image(
                project_id,
                image_id,
                payload,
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

    pub async fn delete_project_image(
        &self,
        project_id: Uuid,
        image_id: Uuid,
    ) -> Result<GeneralResponse, AppError> {
        let image = self
            .db_client
            .get_project_image_by_id(
                project_id,
                image_id,
            )
            .await?
            .ok_or_else(|| {
                AppError::not_found(
                    ResponseMessage::NotFound,
                )
            })?;

        let deleted = self
            .db_client
            .delete_project_image(
                project_id,
                image_id,
            )
            .await?;

        if !deleted {
            return Err(AppError::not_found(
                ResponseMessage::NotFound,
            ));
        }

        if let Err(error) = fs::remove_file(
            Path::new(&image.file_path),
        )
            .await
        {
            tracing::warn!(
                "Failed to remove project image {:?}: {:?}",
                image.file_path,
                error
            );
        }

        Ok(GeneralResponse::success(
            ResponseMessage::ProcessComplete,
        ))
    }

    pub async fn create_project_video(
        &self,
        project_id: Uuid,
        payload: CreateProjectVideoDto,
    ) -> Result<GeneralResponse, AppError> {
        payload
            .validate()
            .map_err(|_| AppError::bad_request(ResponseMessage::BadRequest))?;

        self.get_project_by_id(project_id).await?;

        let video_id = extract_youtube_video_id(&payload.url)
            .ok_or_else(|| {
                AppError::bad_request(
                    ResponseMessage::InvalidYoutubeUrl,
                )
            })?;

        let created_video_id = self
            .db_client
            .create_project_video(
                project_id,
                &video_id,
                payload,
            )
            .await?;

        Ok(GeneralResponse::created(format!(
            "Project video created successfully: {created_video_id}"
        )))
    }

    pub async fn get_project_videos(
        &self,
        project_id: Uuid,
    ) -> Result<Vec<ProjectVideo>, AppError> {
        self.get_project_by_id(project_id).await?;

        Ok(self
            .db_client
            .get_project_videos(project_id)
            .await?)
    }

    pub async fn update_project_video(
        &self,
        project_id: Uuid,
        video_id: Uuid,
        payload: UpdateProjectVideoDto,
    ) -> Result<GeneralResponse, AppError> {
        payload
            .validate()
            .map_err(|_| AppError::bad_request(ResponseMessage::BadRequest))?;

        let extracted_video_id = extract_youtube_video_id(
            &payload.url,
        )
            .ok_or_else(|| {
                AppError::bad_request(
                    ResponseMessage::InvalidYoutubeUrl,
                )
            })?;

        let updated = self
            .db_client
            .update_project_video(
                project_id,
                video_id,
                &extracted_video_id,
                payload,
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

    pub async fn delete_project_video(
        &self,
        project_id: Uuid,
        video_id: Uuid,
    ) -> Result<GeneralResponse, AppError> {
        let deleted = self
            .db_client
            .delete_project_video(
                project_id,
                video_id,
            )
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

    pub async fn create_project_link(
        &self,
        project_id: Uuid,
        payload: CreateProjectLinkDto,
    ) -> Result<GeneralResponse, AppError> {
        payload
            .validate()
            .map_err(|_| AppError::bad_request(ResponseMessage::BadRequest))?;

        self.get_project_by_id(project_id).await?;

        let link_id = self
            .db_client
            .create_project_link(project_id, payload)
            .await?;

        Ok(GeneralResponse::created(format!(
            "Project link created successfully: {link_id}"
        )))
    }

    pub async fn get_project_links(
        &self,
        project_id: Uuid,
    ) -> Result<Vec<ProjectLink>, AppError> {
        self.get_project_by_id(project_id).await?;

        Ok(self
            .db_client
            .get_project_links(project_id)
            .await?)
    }

    pub async fn update_project_link(
        &self,
        project_id: Uuid,
        link_id: Uuid,
        payload: UpdateProjectLinkDto,
    ) -> Result<GeneralResponse, AppError> {
        payload
            .validate()
            .map_err(|_| AppError::bad_request(ResponseMessage::BadRequest))?;

        let updated = self
            .db_client
            .update_project_link(
                project_id,
                link_id,
                payload,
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

    pub async fn delete_project_link(
        &self,
        project_id: Uuid,
        link_id: Uuid,
    ) -> Result<GeneralResponse, AppError> {
        let deleted = self
            .db_client
            .delete_project_link(
                project_id,
                link_id,
            )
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

    pub async fn add_project_skill(
        &self,
        project_id: Uuid,
        payload: AddProjectSkillDto,
    ) -> Result<GeneralResponse, AppError> {
        self.get_project_by_id(project_id).await?;

        let skill_exists = self
            .db_client
            .get_skill_by_id(payload.skill_id)
            .await?
            .is_some();

        if !skill_exists {
            return Err(AppError::not_found(
                ResponseMessage::NotFound,
            ));
        }

        let added = self
            .db_client
            .add_project_skill(project_id, payload)
            .await?;

        if !added {
            return Err(AppError::conflict(
                ResponseMessage::UniqueConstraintViolation,
            ));
        }

        Ok(GeneralResponse::created(
            ResponseMessage::CreatedSuccessfully,
        ))
    }

    pub async fn get_project_skills(
        &self,
        project_id: Uuid,
    ) -> Result<Vec<ProjectSkillDetails>, AppError> {
        self.get_project_by_id(project_id).await?;

        Ok(self
            .db_client
            .get_project_skills(project_id)
            .await?)
    }

    pub async fn update_project_skill(
        &self,
        project_id: Uuid,
        skill_id: Uuid,
        payload: UpdateProjectSkillDto,
    ) -> Result<GeneralResponse, AppError> {
        let updated = self
            .db_client
            .update_project_skill(
                project_id,
                skill_id,
                payload,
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

    pub async fn delete_project_skill(
        &self,
        project_id: Uuid,
        skill_id: Uuid,
    ) -> Result<GeneralResponse, AppError> {
        let deleted = self
            .db_client
            .delete_project_skill(
                project_id,
                skill_id,
            )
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
}

fn validate_project_data(
    status: &str,
    start_date: Option<NaiveDate>,
    end_date: Option<NaiveDate>,
) -> Result<(), AppError> {
    if !matches!(
        status,
        "draft" | "published" | "archived"
    ) {
        return Err(AppError::bad_request(
            ResponseMessage::InvalidProjectStatus,
        ));
    }

    if let (Some(start_date), Some(end_date)) =
        (start_date, end_date)
    {
        if end_date < start_date {
            return Err(AppError::bad_request(
                ResponseMessage::InvalidProjectDates,
            ));
        }
    }

    Ok(())
}