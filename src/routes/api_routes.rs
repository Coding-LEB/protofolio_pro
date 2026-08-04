use std::sync::Arc;
use axum::{
    routing::get,
    Router,
};
use crate::config::app_state::AppState;

pub fn create_api_router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/health", get(health_check))
}

async fn health_check() -> &'static str {
    "AF_Forge API is running"
}