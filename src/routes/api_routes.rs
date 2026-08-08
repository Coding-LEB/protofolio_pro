use std::sync::Arc;
use axum::{middleware, Router};
use crate::config::app_state::AppState;
use crate::handlers::auth_handler::auth_handler;
use crate::handlers::profile_handler::profile_handler;
use crate::handlers::project_handler::project_handler;
use crate::handlers::role_handler::role_handler;
use crate::handlers::skill_handler::skill_handler;
use crate::handlers::user_handler::user_handler;
use crate::middleware::auth_middleware::{auth_middleware};


fn protect_router(
    router: Router<Arc<AppState>>,
    app_state: Arc<AppState>,
) -> Router<Arc<AppState>> {
    router.layer(
        middleware::from_fn_with_state(
            app_state,
            auth_middleware,
        ),
    )
}

pub fn create_api_router(app_state: Arc<AppState>) -> Router<Arc<AppState>> {
    Router::new()
        .nest("/auth", auth_handler(app_state.clone()))
        .nest("/roles", protect_router(role_handler(app_state.clone()), app_state.clone()))
        .nest("/users", protect_router(user_handler(app_state.clone()), app_state.clone()))
        .nest("/profile", profile_handler(app_state.clone()))
        .nest("/skills", skill_handler(app_state.clone()))
        .nest("/projects", project_handler(app_state.clone()))
}

