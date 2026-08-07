use std::sync::Arc;

use axum::{
    extract::{Path, Query, State},
    middleware,
    routing::{delete, get, patch, post},
    Json,
    Router,
};
use uuid::Uuid;

use crate::{
    config::app_state::AppState,
    entity::{
        dtos::skill_dto::{
            CreateSkillDto,
            SkillListQueryDto,
            UpdateSkillDto,
            UpdateSkillVisibilityDto,
        },
        models::skill::Skill,
        responses::{
            app_error::AppError,
            general_response::GeneralResponse,
            pagination_response::PaginationResponse,
        },
    },
    middleware::auth_middleware::auth_middleware,
    require_permission,
    services::skill_service::SkillService,
    utils::permissions,
};

pub fn skill_handler(
    app_state: Arc<AppState>,
) -> Router<Arc<AppState>> {
    let protected_routes = Router::new()
        .route("/",
            post(create_skill).layer(require_permission!(app_state.clone(),permissions::SKILLS_CREATE)))
        .route("/{skill_id}",
            patch(update_skill).layer(require_permission!(app_state.clone(),permissions::SKILLS_UPDATE)))
        .route("/{skill_id}/visibility",
            patch(update_skill_visibility).layer(require_permission!(app_state.clone(),permissions::SKILLS_UPDATE)))
        .route("/{skill_id}",
            delete(delete_skill).layer(require_permission!(app_state.clone(),permissions::SKILLS_DELETE)))
        .layer(middleware::from_fn_with_state(app_state.clone(), auth_middleware));

    Router::new()
        .route("/", get(get_skills))
        .route("/{skill_id}", get(get_skill_by_id))
        .merge(protected_routes)
}

async fn create_skill(
    State(app_state): State<Arc<AppState>>,
    Json(payload): Json<CreateSkillDto>,
) -> Result<Json<GeneralResponse>, AppError> {
    let service = SkillService::new(&app_state.db_client);

    Ok(Json(service.create_skill(payload).await?))
}

async fn get_skills(
    State(app_state): State<Arc<AppState>>,
    Query(query): Query<SkillListQueryDto>,
) -> Result<Json<PaginationResponse<Skill>>, AppError> {
    let service = SkillService::new(&app_state.db_client);

    let response = service
        .get_skills(query.pagination, query.filter)
        .await?;

    Ok(Json(response))
}

async fn get_skill_by_id(
    State(app_state): State<Arc<AppState>>,
    Path(skill_id): Path<Uuid>,
) -> Result<Json<Skill>, AppError> {
    let service = SkillService::new(&app_state.db_client);

    Ok(Json(service.get_skill_by_id(skill_id).await?))
}

async fn update_skill(
    State(app_state): State<Arc<AppState>>,
    Path(skill_id): Path<Uuid>,
    Json(payload): Json<UpdateSkillDto>,
) -> Result<Json<GeneralResponse>, AppError> {
    let service = SkillService::new(&app_state.db_client);

    Ok(Json(
        service.update_skill(skill_id, payload).await?,
    ))
}

async fn update_skill_visibility(
    State(app_state): State<Arc<AppState>>,
    Path(skill_id): Path<Uuid>,
    Json(payload): Json<UpdateSkillVisibilityDto>,
) -> Result<Json<GeneralResponse>, AppError> {
    let service = SkillService::new(&app_state.db_client);

    Ok(Json(
        service
            .update_skill_visibility(skill_id, payload.is_visible)
            .await?,
    ))
}

async fn delete_skill(
    State(app_state): State<Arc<AppState>>,
    Path(skill_id): Path<Uuid>,
) -> Result<Json<GeneralResponse>, AppError> {
    let service = SkillService::new(&app_state.db_client);

    Ok(Json(service.delete_skill(skill_id).await?))
}