use std::sync::Arc;

use axum::{extract::{State}, middleware, routing::{get, patch, post}, Json, Router};
use axum::extract::Multipart;
use crate::{config::app_state::AppState, entity::{
    dtos::profile_dto::{CreateProfileDto, UpdateProfileDto},
    models::profile::Profile,
    responses::{app_error::AppError, general_response::GeneralResponse},
}, require_permission, services::profile_service::ProfileService};
use crate::entity::responses::response_message::ResponseMessage;
use crate::media::upload_config::{MAX_AVATAR_SIZE, MAX_COVER_IMAGE_SIZE, PROFILE_DIRECTORY};
use crate::media::upload_service::UploadService;
use crate::middleware::auth_middleware::auth_middleware;
use crate::utils::permissions;

pub fn profile_handler(
    app_state: Arc<AppState>,
) -> Router<Arc<AppState>> {
    let protected_routes = Router::new()
        .route("/",
            post(create_profile).layer(require_permission!(app_state, permissions::PROFILE_UPDATE)))
        .route("/",
            patch(update_profile).layer(require_permission!(app_state, permissions::PROFILE_UPDATE)))
        .route("/avatar",
            patch(update_profile_avatar).layer(require_permission!(app_state,permissions::PROFILE_UPDATE)))
        .route("/cover",
            patch(update_profile_cover).layer(require_permission!(app_state,permissions::PROFILE_UPDATE)))
        .layer(middleware::from_fn_with_state(app_state.clone(), auth_middleware));

    Router::new()
        .route("/", get(get_profile))
        .merge(protected_routes)
}

async fn create_profile(
    State(app_state): State<Arc<AppState>>,
    Json(payload): Json<CreateProfileDto>,
) -> Result<Json<GeneralResponse>, AppError> {
    let service = ProfileService::new(&app_state.db_client);

    let response = service.create_profile(payload).await?;

    Ok(Json(response))
}

async fn get_profile(
    State(app_state): State<Arc<AppState>>,
) -> Result<Json<Profile>, AppError> {
    let service = ProfileService::new(&app_state.db_client);

    let profile = service.get_profile().await?;

    Ok(Json(profile))
}

async fn update_profile(
    State(app_state): State<Arc<AppState>>,
    Json(payload): Json<UpdateProfileDto>,
) -> Result<Json<GeneralResponse>, AppError> {
    let service = ProfileService::new(&app_state.db_client);

    let response = service
        .update_profile(payload)
        .await?;

    Ok(Json(response))
}

async fn update_profile_avatar(
    State(app_state): State<Arc<AppState>>,
    mut multipart: Multipart,
) -> Result<Json<GeneralResponse>, AppError> {
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|_| AppError::bad_request(ResponseMessage::InvalidFileType))?
    {
        if field.name() == Some("file") {
            let avatar_path = UploadService::save_image(
                field,
                PROFILE_DIRECTORY,
                MAX_AVATAR_SIZE,
            )
                .await?;

            let service = ProfileService::new(&app_state.db_client);

            let response = service
                .update_avatar(avatar_path)
                .await?;

            return Ok(Json(response));
        }
    }

    Err(AppError::bad_request(
        ResponseMessage::InvalidFileType,
    ))
}

async fn update_profile_cover(
    State(app_state): State<Arc<AppState>>,
    mut multipart: Multipart,
) -> Result<Json<GeneralResponse>, AppError> {
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|_| AppError::bad_request(ResponseMessage::InvalidFileType))?
    {
        if field.name() == Some("file") {
            let cover_path = UploadService::save_image(
                field,
                PROFILE_DIRECTORY,
                MAX_COVER_IMAGE_SIZE,
            )
                .await?;

            let service = ProfileService::new(&app_state.db_client);

            let response = service
                .update_cover_image(cover_path)
                .await?;

            return Ok(Json(response));
        }
    }

    Err(AppError::bad_request(
        ResponseMessage::InvalidFileType,
    ))
}
