use std::sync::Arc;

use axum::{Json, Router, extract::State, routing::post, Extension, middleware};
use axum::routing::get;
use axum_extra::extract::cookie::{Cookie, SameSite};
use axum_extra::extract::CookieJar;
use time::Duration;
use crate::{
    config::app_state::AppState,
    entity::dtos::auth_dto::{
        LoginDto,
        LoginResponseDto,
        RegisterDto,
    },
    services::auth_service::AuthService,
};
use crate::entity::dtos::auth_dto::CurrentUserResponseDto;
use crate::entity::dtos::user_dto::{ UserDto};
use crate::entity::responses::app_error::AppError;
use crate::entity::responses::general_response::GeneralResponse;
use crate::middleware::auth_middleware::{auth_middleware};

pub fn auth_handler(app_state: Arc<AppState>) -> Router<Arc<AppState>> {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
        .route("/me", get(current_user).layer( middleware::from_fn_with_state(app_state.clone(), auth_middleware)))
}

async fn register(
    State(app_state): State<Arc<AppState>>,
    Json(payload): Json<RegisterDto>,
) -> Result<Json<GeneralResponse>, AppError> {
    let auth_service = AuthService::new(
        &app_state.db_client,
        &app_state.config,
    );

    let user = auth_service.register(payload).await?;

    let response = GeneralResponse::created(
        format!("User {} created successfully.", user.display_name),
    );

    Ok(Json(response))
}

async fn login(
    State(app_state): State<Arc<AppState>>,
    cookie_jar: CookieJar,
    Json(payload): Json<LoginDto>,
) -> Result<(CookieJar, Json<LoginResponseDto>), AppError> {
    let auth_service = AuthService::new(
        &app_state.db_client,
        &app_state.config,
    );

    let response = auth_service.login(payload).await?;

    let cookie = Cookie::build(("token", response.token.clone()))
        .http_only(true)
        .secure(false)
        .same_site(SameSite::Lax)
        .path("/")
        .max_age(Duration::seconds(
            app_state.config.jwt_maxage,
        ))
        .build();

    let cookie_jar = cookie_jar.add(cookie);

    Ok((cookie_jar, Json(response)))
}


async fn current_user(
    State(app_state): State<Arc<AppState>>,
    Extension(user): Extension<UserDto>
) -> Result<Json<CurrentUserResponseDto>, AppError> {
    let auth_service = AuthService::new(
        &app_state.db_client,
        &app_state.config,
    );

    let response = auth_service
        .get_current_user(user)
        .await?;

    Ok(Json(response))
}
