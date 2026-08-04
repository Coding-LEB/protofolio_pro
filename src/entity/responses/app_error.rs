use axum::response::{IntoResponse, Response};
use sqlx::Error as SqlxError;

use super::{
    general_response::GeneralResponse,
    response_message::ResponseMessage,
};

#[derive(Debug)]
pub enum AppError {
    BadRequest(ResponseMessage),
    Unauthorized(ResponseMessage),
    Forbidden(ResponseMessage),
    NotFound(ResponseMessage),
    Conflict(ResponseMessage),
    Database(SqlxError),
    Internal(ResponseMessage),
}

impl AppError {
    pub fn bad_request(message: ResponseMessage) -> Self {
        Self::BadRequest(message)
    }

    pub fn unauthorized(message: ResponseMessage) -> Self {
        Self::Unauthorized(message)
    }

    pub fn forbidden(message: ResponseMessage) -> Self {
        Self::Forbidden(message)
    }

    pub fn not_found(message: ResponseMessage) -> Self {
        Self::NotFound(message)
    }

    pub fn conflict(message: ResponseMessage) -> Self {
        Self::Conflict(message)
    }

    pub fn internal(message: ResponseMessage) -> Self {
        Self::Internal(message)
    }
}

impl From<SqlxError> for AppError {
    fn from(error: SqlxError) -> Self {
        match error {
            SqlxError::RowNotFound => {
                Self::NotFound(ResponseMessage::NotFound)
            }

            SqlxError::Database(database_error)
            if database_error.code().as_deref() == Some("23505") =>
                {
                    Self::Conflict(
                        ResponseMessage::UniqueConstraintViolation,
                    )
                }

            error => Self::Database(error),
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        match self {
            Self::BadRequest(message) => {
                GeneralResponse::bad_request(message.to_string())
                    .into_response()
            }

            Self::Unauthorized(message) => {
                GeneralResponse::unauthorized(message.to_string())
                    .into_response()
            }

            Self::Forbidden(message) => {
                GeneralResponse::forbidden(message.to_string())
                    .into_response()
            }

            Self::NotFound(message) => {
                GeneralResponse::not_found(message.to_string())
                    .into_response()
            }

            Self::Conflict(message) => {
                GeneralResponse::conflict(message.to_string())
                    .into_response()
            }

            Self::Database(error) => {
                tracing::error!("Database error: {:?}", error);

                GeneralResponse::server_error(
                    ResponseMessage::DatabaseError.to_string(),
                )
                    .into_response()
            }

            Self::Internal(message) => {
                tracing::error!("Internal application error: {}", message);

                GeneralResponse::server_error(message.to_string())
                    .into_response()
            }
        }
    }
}