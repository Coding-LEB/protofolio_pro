use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GeneralResponse {
    pub flag: bool,
    pub message: String,
    pub status: u16,
}

impl GeneralResponse {
    pub fn success(message: impl Into<String>) -> Self {
        Self {
            flag: true,
            message: message.into(),
            status: StatusCode::OK.as_u16(),
        }
    }

    pub fn created(message: impl Into<String>) -> Self {
        Self {
            flag: true,
            message: message.into(),
            status: StatusCode::CREATED.as_u16(),
        }
    }

    pub fn bad_request(message: impl Into<String>) -> Self {
        Self {
            flag: false,
            message: message.into(),
            status: StatusCode::BAD_REQUEST.as_u16(),
        }
    }

    pub fn unauthorized(message: impl Into<String>) -> Self {
        Self {
            flag: false,
            message: message.into(),
            status: StatusCode::UNAUTHORIZED.as_u16(),
        }
    }

    pub fn forbidden(message: impl Into<String>) -> Self {
        Self {
            flag: false,
            message: message.into(),
            status: StatusCode::FORBIDDEN.as_u16(),
        }
    }

    pub fn not_found(message: impl Into<String>) -> Self {
        Self {
            flag: false,
            message: message.into(),
            status: StatusCode::NOT_FOUND.as_u16(),
        }
    }

    pub fn conflict(message: impl Into<String>) -> Self {
        Self {
            flag: false,
            message: message.into(),
            status: StatusCode::CONFLICT.as_u16(),
        }
    }

    pub fn server_error(message: impl Into<String>) -> Self {
        Self {
            flag: false,
            message: message.into(),
            status: StatusCode::INTERNAL_SERVER_ERROR.as_u16(),
        }
    }
}

impl IntoResponse for GeneralResponse {
    fn into_response(self) -> Response {
        let status = StatusCode::from_u16(self.status)
            .unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);

        (status, Json(self)).into_response()
    }
}