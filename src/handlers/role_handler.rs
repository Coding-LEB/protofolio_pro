use std::sync::Arc;
use uuid::Uuid;

use axum::{
    Json,
    Router,
    extract::{Path, Query, State},
    routing::{delete, get, patch, post},
};

use crate::{
    config::app_state::AppState,
    utils::permissions,
    entity::{
        dtos::{
            role_dto::{
                CreateRoleDto,
                RoleListQueryDto,
                RolePermissionDto,
                UpdateRoleDto,
                UpdateRolePermissionDto,
            },
        },
        responses::{
            app_error::AppError,
            general_response::GeneralResponse,
            pagination_response::PaginationResponse,
        },
        models::role::Role,
    },
    services::role_service::RoleService,
    require_permission
};

pub fn role_handler(
    app_state: Arc<AppState>,
) -> Router<Arc<AppState>> {
    Router::new()
        .route("/",
            post(create_role).layer(require_permission!(app_state, permissions::ROLES_MANAGE)))
        .route("/",
            get(get_roles).layer(require_permission!(app_state, permissions::ROLES_VIEW)))
        .route("/{role_id}",
            get(get_role_by_id).layer(require_permission!(app_state, permissions::ROLES_VIEW)))
        .route("/{role_id}",
               patch(update_role).layer(require_permission!(app_state, permissions::ROLES_MANAGE)))
        .route("/{role_id}",
               delete(delete_role).layer(require_permission!(app_state, permissions::ROLES_MANAGE)))
        .route("/{role_id}/permissions",
            get(get_role_permissions).layer(require_permission!(app_state, permissions::ROLES_MANAGE)))
        .route("/{role_id}/permissions/{permission_id}",
            patch(update_role_permission).layer(require_permission!(app_state, permissions::ROLES_MANAGE)))
}

async fn create_role(
    State(app_state): State<Arc<AppState>>,
    Json(payload): Json<CreateRoleDto>,
) -> Result<Json<GeneralResponse>, AppError> {
    let service = RoleService::new(
        &app_state.db_client,
    );

    let role_id = service.create_role(payload).await?;

    Ok(Json(GeneralResponse::created(
        format!("Role created successfully: {}", role_id),
    )))
}

async fn get_roles(
    State(app_state): State<Arc<AppState>>,
    Query(query): Query<RoleListQueryDto>,
) -> Result<
    Json<PaginationResponse<Role>>, AppError, > {
    let service = RoleService::new(
        &app_state.db_client,
    );

    let response = service
        .get_roles(
            query.pagination,
            query.filter,
        )
        .await?;

    Ok(Json(response))
}

async fn get_role_by_id(
    State(app_state): State<Arc<AppState>>,
    Path(role_id): Path<Uuid>,
) -> Result<Json<Role>, AppError> {
    let service = RoleService::new(
        &app_state.db_client,
    );

    let response = service
        .get_role_by_id(role_id)
        .await?;

    Ok(Json(response))
}

async fn update_role(
    State(app_state): State<Arc<AppState>>,
    Path(role_id): Path<Uuid>,
    Json(payload): Json<UpdateRoleDto>,
) -> Result<Json<GeneralResponse>, AppError> {
    let service = RoleService::new(
        &app_state.db_client,
    );

    let response = service
        .update_role(role_id, payload)
        .await?;

    Ok(Json(response))
}

async fn delete_role(
    State(app_state): State<Arc<AppState>>,
    Path(role_id): Path<Uuid>,
) -> Result<Json<GeneralResponse>, AppError> {
    let service = RoleService::new(
        &app_state.db_client,
    );

    let response = service
        .delete_role(role_id)
        .await?;

    Ok(Json(response))
}

async fn get_role_permissions(
    State(app_state): State<Arc<AppState>>,
    Path(role_id): Path<Uuid>,
) -> Result<Json<Vec<RolePermissionDto>>, AppError> {
    let service = RoleService::new(
        &app_state.db_client,
    );

    let response = service
        .get_role_permissions(role_id)
        .await?;

    Ok(Json(response))
}

async fn update_role_permission(
    State(app_state): State<Arc<AppState>>,
    Path((role_id, permission_id)): Path<(Uuid, Uuid)>,
    Json(payload): Json<UpdateRolePermissionDto>,
) -> Result<Json<GeneralResponse>, AppError> {
    let service = RoleService::new(
        &app_state.db_client,
    );

    let response = service
        .update_role_permission(
            role_id,
            permission_id,
            payload,
        )
        .await?;

    Ok(Json(response))
}
