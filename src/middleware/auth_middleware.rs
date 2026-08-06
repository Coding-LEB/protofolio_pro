use std::sync::Arc;

use axum::{extract::{Request, State}, http::header, middleware, middleware::Next, response::Response, Router};
use axum_extra::extract::CookieJar;

use crate::{
    config::app_state::AppState,
    repositories::user_repository::UserRepository,
    utils::token::decode_access_token,
};
use crate::entity::dtos::user_dto::UserDto;
use crate::entity::responses::app_error::AppError;
use crate::entity::responses::response_message::ResponseMessage;

pub async fn auth_middleware(
    State(app_state): State<Arc<AppState>>,
    cookie_jar: CookieJar,
    mut request: Request,
    next: Next,
) -> Result<Response, AppError> {
    let token = cookie_jar
        .get("token")
        .map(|cookie| cookie.value().to_owned())
        .or_else(|| {
            request
                .headers()
                .get(header::AUTHORIZATION)
                .and_then(|value| value.to_str().ok())
                .and_then(|value| {
                    value
                        .strip_prefix("Bearer ")
                        .map(str::to_owned)
                })
        })
        .ok_or_else(|| {
            AppError::unauthorized(
                ResponseMessage::TokenNotProvided,
            )
        })?;

    let user_id = decode_access_token(
        &token,
        &app_state.config,
    )?;

    let user = app_state
        .db_client
        .find_user_by_id(user_id)
        .await?
        .ok_or_else(|| {
            AppError::unauthorized(
                ResponseMessage::UserNoLongerExists,
            )
        })?;

    if !user.is_active {
        return Err(AppError::unauthorized(
            ResponseMessage::PermissionDenied,
        ));
    }

    request
        .extensions_mut()
        .insert(UserDto::from(user));

    Ok(next.run(request).await)
}


pub fn protect_router(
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
