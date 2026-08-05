use std::sync::Arc;

use axum::{
    Extension,
    extract::{Request, State},
    middleware::Next,
    response::Response,
};

use crate::{
    config::app_state::AppState,
    entity::dtos::user_dto::AuthenticatedUser,
    services::authorization_service::AuthorizationService,
    entity:: {
        responses:: {
            app_error::AppError,
            response_message::ResponseMessage
        }
    }
};

#[derive(Debug, Clone)]
pub struct RequirePermission(pub &'static str);

pub async fn permission_middleware(
    State(app_state): State<Arc<AppState>>,
    Extension(user): Extension<AuthenticatedUser>,
    Extension(required_permission): Extension<RequirePermission>,
    request: Request,
    next: Next,
) -> Result<Response, AppError> {
    let authorization_service =
        AuthorizationService::new(&app_state.db_client);

    let has_permission = authorization_service
        .has_permission(
            user.id,
            required_permission.0,
        )
        .await?;

    if !has_permission {
        return Err(AppError::forbidden(
            ResponseMessage::PermissionDenied,
        ));
    }

    Ok(next.run(request).await)
}

#[macro_export]
macro_rules! require_permission {
    ($state:expr, $permission:expr) => {{
        tower::ServiceBuilder::new()
            .layer(axum::Extension(
                $crate::middleware::permission_middleware::RequirePermission(
                    $permission,
                ),
            ))
            .layer(
                axum::middleware::from_fn_with_state(
                    $state.clone(),
                    $crate::middleware::permission_middleware::permission_middleware,
                ),
            )
    }};
}