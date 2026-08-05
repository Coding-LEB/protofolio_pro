use std::sync::Arc;
use axum::{middleware, routing::get, Extension, Router};
use crate::config::app_state::AppState;
use crate::entity::dtos::user_dto::AuthenticatedUser;
use crate::entity::responses::general_response::GeneralResponse;
use crate::handlers::auth_handler::auth_handler;
use crate::middleware::auth_middleware::auth_middleware;
use crate::require_permission;
use crate::utils::permissions;

pub fn protected_handler(app_state: Arc<AppState>) -> Router<Arc<AppState>> {
    Router::new()
        .route("/health", get(protected_health))
            .layer(middleware::from_fn_with_state(app_state.clone(), auth_middleware))
}

pub fn authorized_handler(app_state: Arc<AppState>) -> Router<Arc<AppState>> {
    Router::new()
        .route("/health", get(authorized_health))
            .layer(require_permission!(app_state,permissions::PROJECTS_VIEW))
}

pub fn create_api_router(app_state: Arc<AppState>) -> Router<Arc<AppState>> {
    Router::new()
        .nest("/auth", auth_handler())
        .route("/health", get(health_check))
        .nest("/protected", protected_handler(app_state.clone()))
        .nest(
            "/authorized",
            authorized_handler(app_state.clone())
                .layer(middleware::from_fn_with_state(app_state.clone(), auth_middleware)))
}

async fn health_check() -> GeneralResponse {
    GeneralResponse::success("AF_Forge API is running")
}

async fn protected_health(
    Extension(_user): Extension<AuthenticatedUser>,
) -> GeneralResponse {
    GeneralResponse::success(
        "Authenticated request accepted",
    )
}

async fn authorized_health(
    Extension(_user): Extension<AuthenticatedUser>,
) -> GeneralResponse {
    GeneralResponse::success(
        "Authorization request accepted",
    )
}