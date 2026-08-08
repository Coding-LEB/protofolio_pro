use std::sync::Arc;

use axum::{
    extract::{
        DefaultBodyLimit,
        Multipart,
        Path,
        Query,
        State,
    },
    middleware,
    routing::{
        delete,
        get,
        patch,
        post,
    },
    Json,
    Router,
};
use uuid::Uuid;

use crate::{
    config::app_state::AppState,
    entity::{
        dtos::project_dto::{
            AddProjectSkillDto,
            CreateProjectDto,
            CreateProjectImageDto,
            CreateProjectLinkDto,
            CreateProjectVideoDto,
            ProjectDetailsDto,
            ProjectListQueryDto,
            UpdateProjectDto,
            UpdateProjectImageDto,
            UpdateProjectLinkDto,
            UpdateProjectSkillDto,
            UpdateProjectVideoDto,
        },
        models::project::Project,
        responses::{
            app_error::AppError,
            general_response::GeneralResponse,
            pagination_response::PaginationResponse,
            response_message::ResponseMessage,
        },
    },
    media::{
        upload_config::{
            MAX_PROJECT_IMAGE_SIZE,
            PROJECTS_DIRECTORY,
        },
        upload_service::UploadService,
    },
    middleware::auth_middleware::auth_middleware,
    require_permission,
    services::project_service::ProjectService,
    utils::permissions,
};

pub fn project_handler(
    app_state: Arc<AppState>,
) -> Router<Arc<AppState>> {
    let protected_routes = Router::new()
        .route("/manage",
            get(get_projects_for_management)
                .layer(require_permission!(app_state.clone(),permissions::PROJECTS_VIEW)))
        .route("/manage/{project_id}",
            get(get_project_details_for_management)
                .layer(require_permission!(app_state.clone(),permissions::PROJECTS_VIEW)))
        .route("/",
            post(create_project)
                .layer(require_permission!(app_state.clone(),permissions::PROJECTS_CREATE)))
        .route("/{project_id}",
            patch(update_project)
                .layer(require_permission!(app_state.clone(),permissions::PROJECTS_UPDATE)))
        .route("/{project_id}",
            delete(delete_project)
                .layer(require_permission!(app_state.clone(),permissions::PROJECTS_DELETE)))
        .route("/{project_id}/images",
            post(upload_project_image)
                .layer(DefaultBodyLimit::max(MAX_PROJECT_IMAGE_SIZE + 1024 * 1024))
                .layer(require_permission!(app_state.clone(),permissions::PROJECTS_UPDATE)))
        .route("/{project_id}/images/{image_id}",
            patch(update_project_image)
                .layer(require_permission!(app_state.clone(),permissions::PROJECTS_UPDATE)))
        .route("/{project_id}/images/{image_id}",
            delete(delete_project_image)
                .layer(require_permission!(app_state.clone(),permissions::PROJECTS_UPDATE)))
        .route("/{project_id}/videos",
            post(create_project_video)
                .layer(require_permission!(app_state.clone(),permissions::PROJECTS_UPDATE)))
        .route("/{project_id}/videos/{video_id}",
            patch(update_project_video)
                .layer(require_permission!(app_state.clone(),permissions::PROJECTS_UPDATE)))
        .route("/{project_id}/videos/{video_id}",
            delete(delete_project_video)
                .layer(require_permission!(app_state.clone(),permissions::PROJECTS_UPDATE)))
        .route("/{project_id}/links",
            post(create_project_link)
                .layer(require_permission!(app_state.clone(),permissions::PROJECTS_UPDATE)))
        .route("/{project_id}/links/{link_id}",
            patch(update_project_link)
                .layer(require_permission!(app_state.clone(),permissions::PROJECTS_UPDATE)))
        .route("/{project_id}/links/{link_id}",
            delete(delete_project_link)
                .layer(require_permission!(app_state.clone(),permissions::PROJECTS_UPDATE)))
        .route("/{project_id}/skills",
            post(add_project_skill)
                .layer(require_permission!(app_state.clone(),permissions::PROJECTS_UPDATE)))
        .route("/{project_id}/skills/{skill_id}",
            patch(update_project_skill)
                .layer(require_permission!(app_state.clone(),permissions::PROJECTS_UPDATE)))
        .route("/{project_id}/skills/{skill_id}",
            delete(delete_project_skill)
                .layer(require_permission!(app_state.clone(),permissions::PROJECTS_UPDATE)))
        .layer(middleware::from_fn_with_state(app_state.clone(), auth_middleware));

    Router::new()
        .route("/", get(get_public_projects))
        .route("/{project_id}", get(get_public_project_details))
        .merge(protected_routes)
}

async fn get_public_projects(
    State(app_state): State<Arc<AppState>>,
    Query(query): Query<ProjectListQueryDto>,
) -> Result<Json<PaginationResponse<Project>>, AppError> {
    let service = ProjectService::new(&app_state.db_client);

    let response = service
        .get_public_projects(
            query.pagination,
            query.filter,
        )
        .await?;

    Ok(Json(response))
}

async fn get_public_project_details(
    State(app_state): State<Arc<AppState>>,
    Path(project_id): Path<Uuid>,
) -> Result<Json<ProjectDetailsDto>, AppError> {
    let service = ProjectService::new(&app_state.db_client);

    Ok(Json(
        service
            .get_public_project_details(project_id)
            .await?,
    ))
}

async fn get_projects_for_management(
    State(app_state): State<Arc<AppState>>,
    Query(query): Query<ProjectListQueryDto>,
) -> Result<Json<PaginationResponse<Project>>, AppError> {
    let service = ProjectService::new(&app_state.db_client);

    let response = service
        .get_projects(
            query.pagination,
            query.filter,
        )
        .await?;

    Ok(Json(response))
}

async fn get_project_details_for_management(
    State(app_state): State<Arc<AppState>>,
    Path(project_id): Path<Uuid>,
) -> Result<Json<ProjectDetailsDto>, AppError> {
    let service = ProjectService::new(&app_state.db_client);

    Ok(Json(
        service
            .get_project_details(project_id)
            .await?,
    ))
}

async fn create_project(
    State(app_state): State<Arc<AppState>>,
    Json(payload): Json<CreateProjectDto>,
) -> Result<Json<GeneralResponse>, AppError> {
    let service = ProjectService::new(&app_state.db_client);

    Ok(Json(service.create_project(payload).await?))
}

async fn update_project(
    State(app_state): State<Arc<AppState>>,
    Path(project_id): Path<Uuid>,
    Json(payload): Json<UpdateProjectDto>,
) -> Result<Json<GeneralResponse>, AppError> {
    let service = ProjectService::new(&app_state.db_client);

    Ok(Json(
        service
            .update_project(project_id, payload)
            .await?,
    ))
}

async fn delete_project(
    State(app_state): State<Arc<AppState>>,
    Path(project_id): Path<Uuid>,
) -> Result<Json<GeneralResponse>, AppError> {
    let service = ProjectService::new(&app_state.db_client);

    Ok(Json(
        service.delete_project(project_id).await?,
    ))
}

async fn upload_project_image(
    State(app_state): State<Arc<AppState>>,
    Path(project_id): Path<Uuid>,
    mut multipart: Multipart,
) -> Result<Json<GeneralResponse>, AppError> {
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|_| {
            AppError::bad_request(
                ResponseMessage::InvalidFileType,
            )
        })?
    {
        if field.name() == Some("file") {
            let uploaded_image =
                UploadService::save_image_with_metadata(
                    field,
                    PROJECTS_DIRECTORY,
                    MAX_PROJECT_IMAGE_SIZE,
                )
                    .await?;

            let payload = CreateProjectImageDto {
                file_path: uploaded_image.file_path,
                file_name: uploaded_image.file_name,
                alt_text: None,
                display_order: 0,
                is_cover: false,
                file_size: uploaded_image.file_size,
                mime_type: uploaded_image.mime_type,
            };

            let service = ProjectService::new(
                &app_state.db_client,
            );

            return Ok(Json(
                service
                    .create_project_image(
                        project_id,
                        payload,
                    )
                    .await?,
            ));
        }
    }

    Err(AppError::bad_request(
        ResponseMessage::InvalidFileType,
    ))
}

async fn update_project_image(
    State(app_state): State<Arc<AppState>>,
    Path((project_id, image_id)): Path<(Uuid, Uuid)>,
    Json(payload): Json<UpdateProjectImageDto>,
) -> Result<Json<GeneralResponse>, AppError> {
    let service = ProjectService::new(&app_state.db_client);

    Ok(Json(
        service
            .update_project_image(
                project_id,
                image_id,
                payload,
            )
            .await?,
    ))
}

async fn delete_project_image(
    State(app_state): State<Arc<AppState>>,
    Path((project_id, image_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<GeneralResponse>, AppError> {
    let service = ProjectService::new(&app_state.db_client);

    Ok(Json(
        service
            .delete_project_image(project_id, image_id)
            .await?,
    ))
}

async fn create_project_video(
    State(app_state): State<Arc<AppState>>,
    Path(project_id): Path<Uuid>,
    Json(payload): Json<CreateProjectVideoDto>,
) -> Result<Json<GeneralResponse>, AppError> {
    let service = ProjectService::new(&app_state.db_client);

    Ok(Json(
        service
            .create_project_video(project_id, payload)
            .await?,
    ))
}

async fn update_project_video(
    State(app_state): State<Arc<AppState>>,
    Path((project_id, video_id)): Path<(Uuid, Uuid)>,
    Json(payload): Json<UpdateProjectVideoDto>,
) -> Result<Json<GeneralResponse>, AppError> {
    let service = ProjectService::new(&app_state.db_client);

    Ok(Json(
        service
            .update_project_video(
                project_id,
                video_id,
                payload,
            )
            .await?,
    ))
}

async fn delete_project_video(
    State(app_state): State<Arc<AppState>>,
    Path((project_id, video_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<GeneralResponse>, AppError> {
    let service = ProjectService::new(&app_state.db_client);

    Ok(Json(
        service
            .delete_project_video(project_id, video_id)
            .await?,
    ))
}

async fn create_project_link(
    State(app_state): State<Arc<AppState>>,
    Path(project_id): Path<Uuid>,
    Json(payload): Json<CreateProjectLinkDto>,
) -> Result<Json<GeneralResponse>, AppError> {
    let service = ProjectService::new(&app_state.db_client);

    Ok(Json(
        service
            .create_project_link(project_id, payload)
            .await?,
    ))
}

async fn update_project_link(
    State(app_state): State<Arc<AppState>>,
    Path((project_id, link_id)): Path<(Uuid, Uuid)>,
    Json(payload): Json<UpdateProjectLinkDto>,
) -> Result<Json<GeneralResponse>, AppError> {
    let service = ProjectService::new(&app_state.db_client);

    Ok(Json(
        service
            .update_project_link(
                project_id,
                link_id,
                payload,
            )
            .await?,
    ))
}

async fn delete_project_link(
    State(app_state): State<Arc<AppState>>,
    Path((project_id, link_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<GeneralResponse>, AppError> {
    let service = ProjectService::new(&app_state.db_client);

    Ok(Json(
        service
            .delete_project_link(project_id, link_id)
            .await?,
    ))
}

async fn add_project_skill(
    State(app_state): State<Arc<AppState>>,
    Path(project_id): Path<Uuid>,
    Json(payload): Json<AddProjectSkillDto>,
) -> Result<Json<GeneralResponse>, AppError> {
    let service = ProjectService::new(&app_state.db_client);

    Ok(Json(
        service
            .add_project_skill(project_id, payload)
            .await?,
    ))
}

async fn update_project_skill(
    State(app_state): State<Arc<AppState>>,
    Path((project_id, skill_id)): Path<(Uuid, Uuid)>,
    Json(payload): Json<UpdateProjectSkillDto>,
) -> Result<Json<GeneralResponse>, AppError> {
    let service = ProjectService::new(&app_state.db_client);

    Ok(Json(
        service
            .update_project_skill(
                project_id,
                skill_id,
                payload,
            )
            .await?,
    ))
}

async fn delete_project_skill(
    State(app_state): State<Arc<AppState>>,
    Path((project_id, skill_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<GeneralResponse>, AppError> {
    let service = ProjectService::new(&app_state.db_client);

    Ok(Json(
        service
            .delete_project_skill(project_id, skill_id)
            .await?,
    ))
}