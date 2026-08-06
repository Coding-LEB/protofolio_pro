use std::sync::Arc;

use axum::http::{HeaderValue, Method};
use axum::http::header::{ACCEPT, AUTHORIZATION, CONTENT_TYPE};
use axum::Router;
use dotenvy::dotenv;
use sqlx::postgres::PgPoolOptions;
use tokio::net::TcpListener;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;
use tracing_subscriber::filter::LevelFilter;

use crate::config::app_state::AppState;
use crate::config::config::Config;
use crate::config::db_client::DbClient;
use crate::media::upload_config::ensure_upload_directories;
use crate::routes::api_routes::create_api_router;
use crate::utils::bootstrap;

mod config;
mod routes;
pub mod entity;
pub mod utils;
pub mod repositories;
pub mod services;
pub mod handlers;
pub mod middleware;
pub mod media;

#[tokio::main]
async fn main() {
    //region Tracing and .Env
    tracing_subscriber::fmt()
        .with_max_level(LevelFilter::INFO)
        .init();

    dotenv().expect("Failed to load .env file");
    //endregion

    //region Config, Pool, DB Client, Default User and App State
    let config = Config::from_env();

    ensure_upload_directories()
        .expect("Failed to create upload directories");

    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&config.database_url)
        .await
        .expect("Failed to connect to PostgreSQL");

    let db_client = DbClient::new(pool);

    bootstrap::ensure_initial_owner(
        &config,
        &db_client,
    )
        .await
        .expect("Failed to create initial owner");

    let app_state = Arc::new(AppState {
        config: config.clone(),
        db_client,
    });
    //endregion

    //region Cors
    let cors = CorsLayer::new()
        .allow_origin(
            config
                .frontend_base_url
                .parse::<HeaderValue>()
                .expect("Invalid frontend base URL"),
        )
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([
            AUTHORIZATION,
            ACCEPT,
            CONTENT_TYPE,
        ])
        .allow_credentials(true);
    //endregion

    //region Router
    let app = Router::<Arc<AppState>>::new()
        .nest(
            "/api/v1",
            create_api_router(app_state.clone()),
        )
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(app_state);
    //endregion

    //region Address and listener
    let address = format!("0.0.0.0:{}", config.port);

    let listener = TcpListener::bind(&address)
        .await
        .expect("Failed to bind server address");
    //endregion

    //region Running App
    println!("Server is running on http://localhost:{}", config.port);

    axum::serve(listener, app)
        .await
        .expect("Server error");
    //endregion
}
