use chrono::{Duration, Utc};
use jsonwebtoken::{
    Algorithm,
    DecodingKey,
    EncodingKey,
    Header,
    Validation,
    decode,
    encode,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    config::config::Config,
};
use crate::entity::responses::app_error::AppError;
use crate::entity::responses::response_message::ResponseMessage;


const TOKEN_ALGORITHM: Algorithm = Algorithm::HS256;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenClaims {
    pub sub: String,
    pub iat: usize,
    pub exp: usize,
}

pub fn create_access_token(
    user_id: Uuid,
    config: &Config,
) -> Result<String, AppError> {
    let now = Utc::now();

    let issued_at = now.timestamp() as usize;
    let expires_at = (now + Duration::seconds(config.jwt_maxage))
        .timestamp() as usize;

    let claims = TokenClaims {
        sub: user_id.to_string(),
        iat: issued_at,
        exp: expires_at,
    };

    encode(
        &Header::new(TOKEN_ALGORITHM),
        &claims,
        &EncodingKey::from_secret(config.jwt_secret.as_bytes()),
    )
        .map_err(|_| {
            AppError::internal(ResponseMessage::ServerError)
        })
}

pub fn decode_access_token(
    token: &str,
    config: &Config,
) -> Result<Uuid, AppError> {
    let validation = Validation::new(TOKEN_ALGORITHM);

    let token_data = decode::<TokenClaims>(
        token,
        &DecodingKey::from_secret(config.jwt_secret.as_bytes()),
        &validation,
    )
        .map_err(|_| {
            AppError::unauthorized(ResponseMessage::InvalidToken)
        })?;

    Uuid::parse_str(&token_data.claims.sub)
        .map_err(|_| {
            AppError::unauthorized(ResponseMessage::InvalidToken)
        })
}