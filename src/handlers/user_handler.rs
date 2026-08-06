use std::sync::Arc;

use uuid::Uuid;
use axum::{
    Json,
    Router,
    extract::{Path, Query, State, Multipart},
    routing::{delete, get, patch},
};

use crate::{utils::permissions, config::app_state::AppState, entity::{
    dtos::{
        user_dto::{
            ResetUserPasswordDto,
            UpdateUserDto,
            UpdateUserRoleDto,
            UpdateUserStatusDto,
            UserDto,
            UserListQueryDto,
        },
    },
    responses::{
        app_error::AppError,
        general_response::GeneralResponse,
        pagination_response::PaginationResponse,
    },
}, services::user_service::UserService, require_permission};
use crate::entity::responses::response_message::ResponseMessage;
use crate::media::upload_config::{AVATARS_DIRECTORY, MAX_AVATAR_SIZE};
use crate::media::upload_service::UploadService;

pub fn user_handler(
    app_state: Arc<AppState>,
) -> Router<Arc<AppState>> {
     Router::new()
        .route("/",
            get(get_users).layer(require_permission!(app_state, permissions::USERS_VIEW)))
        .route("/{user_id}",
            get(get_user_by_id).layer(require_permission!(app_state, permissions::USERS_VIEW)))
        .route("/{user_id}",
            patch(update_user).layer(require_permission!(app_state, permissions::USERS_UPDATE)))
        .route("/{user_id}/role",
            patch(update_user_role).layer(require_permission!(app_state, permissions::USERS_UPDATE)))
        .route("/{user_id}/status",
            patch(update_user_status).layer(require_permission!(app_state, permissions::USERS_UPDATE)))
        .route("/{user_id}/password",
            patch(reset_user_password).layer(require_permission!(app_state, permissions::USERS_UPDATE)))
        .route("/{user_id}",
            delete(delete_user).layer(require_permission!(app_state, permissions::USERS_DELETE)))
         .route("/{user_id}/avatar",
             patch(update_user_avatar).layer(crate::require_permission!(app_state, permissions::USERS_UPDATE)))
}

async fn get_users(
    State(app_state): State<Arc<AppState>>,
    Query(query): Query<UserListQueryDto>,
) -> Result<
    Json<PaginationResponse<UserDto>>,
    AppError,
> {
    let user_service =
        UserService::new(&app_state.db_client);

    let response = user_service
        .get_users(
            query.pagination,
            query.filter,
        )
        .await?;

    Ok(Json(response))
}

async fn get_user_by_id(
    State(app_state): State<Arc<AppState>>,
    Path(user_id): Path<Uuid>,
) -> Result<Json<UserDto>, AppError> {
    let user_service =
        UserService::new(&app_state.db_client);

    let response = user_service
        .get_user_by_id(user_id)
        .await?;

    Ok(Json(response))
}

async fn update_user(
    State(app_state): State<Arc<AppState>>,
    Path(user_id): Path<Uuid>,
    Json(payload): Json<UpdateUserDto>,
) -> Result<Json<GeneralResponse>, AppError> {
    let user_service =
        UserService::new(&app_state.db_client);

    let response = user_service
        .update_user(user_id, payload)
        .await?;

    Ok(Json(response))
}

async fn update_user_role(
    State(app_state): State<Arc<AppState>>,
    Path(user_id): Path<Uuid>,
    Json(payload): Json<UpdateUserRoleDto>,
) -> Result<Json<GeneralResponse>, AppError> {
    let user_service =
        UserService::new(&app_state.db_client);

    let response = user_service
        .update_user_role(user_id, payload)
        .await?;

    Ok(Json(response))
}

async fn update_user_status(
    State(app_state): State<Arc<AppState>>,
    Path(user_id): Path<Uuid>,
    Json(payload): Json<UpdateUserStatusDto>,
) -> Result<Json<GeneralResponse>, AppError> {
    let user_service =
        UserService::new(&app_state.db_client);

    let response = user_service
        .update_user_status(user_id, payload)
        .await?;

    Ok(Json(response))
}

async fn reset_user_password(
    State(app_state): State<Arc<AppState>>,
    Path(user_id): Path<Uuid>,
    Json(payload): Json<ResetUserPasswordDto>,
) -> Result<Json<GeneralResponse>, AppError> {
    let user_service =
        UserService::new(&app_state.db_client);

    let response = user_service
        .reset_user_password(user_id, payload)
        .await?;

    Ok(Json(response))
}

async fn delete_user(
    State(app_state): State<Arc<AppState>>,
    Path(user_id): Path<Uuid>,
) -> Result<Json<GeneralResponse>, AppError> {
    let user_service =
        UserService::new(&app_state.db_client);

    let response = user_service
        .delete_user(user_id)
        .await?;

    Ok(Json(response))
}

async fn update_user_avatar(
    State(app_state): State<Arc<AppState>>,
    Path(user_id): Path<Uuid>,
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
            let avatar_path = UploadService::save_image(
                field,
                AVATARS_DIRECTORY,
                MAX_AVATAR_SIZE,
            )
                .await?;

            let user_service =
                UserService::new(&app_state.db_client);

            let response = user_service
                .update_avatar(user_id, avatar_path)
                .await?;

            return Ok(Json(response));
        }
    }

    Err(AppError::bad_request(
        ResponseMessage::InvalidFileType,
    ))
}
