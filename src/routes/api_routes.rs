use std::sync::Arc;
use axum::{ Router};
use crate::config::app_state::AppState;
use crate::handlers::auth_handler::auth_handler;
use crate::handlers::user_handler::user_handler;
use crate::middleware::auth_middleware::{ protect_router};



pub fn create_api_router(app_state: Arc<AppState>) -> Router<Arc<AppState>> {
    Router::new()
        .nest("/auth", auth_handler(app_state.clone()))
        .nest("/users", protect_router(user_handler(app_state.clone()), app_state.clone()))
}

