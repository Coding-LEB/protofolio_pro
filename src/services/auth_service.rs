use validator::Validate;

use crate::{
    config::db_client::DbClient,
    entity::{
        dtos::{
            auth_dto::RegisterDto,
            user_dto::UserDto,
        },
    },
    repositories::auth_repository::AuthRepository,
    utils::password::hash_password,
};
use crate::config::config::Config;
use crate::entity::dtos::auth_dto::{CurrentUserResponseDto, LoginDto, LoginResponseDto};
use crate::entity::responses::app_error::AppError;
use crate::entity::responses::response_message::ResponseMessage;
use crate::services::authorization_service::AuthorizationService;
use crate::utils::password::verify_password;
use crate::utils::token::create_access_token;

pub struct AuthService<'a> {
    db_client: &'a DbClient,
    config: &'a Config,
}

impl<'a> AuthService<'a> {
    pub fn new(
        db_client: &'a DbClient,
        config: &'a Config,
    ) -> Self {
        Self {
            db_client,
            config,
        }
    }

    pub async fn register(
        &self,
        dto: RegisterDto,
    ) -> Result<UserDto, AppError> {
        dto.validate().map_err(|_| {
            AppError::bad_request(ResponseMessage::BadRequest)
        })?;

        let email = dto.email.trim().to_lowercase();

        let existing_user = self
            .db_client
            .find_user_by_email(&email)
            .await?;

        if existing_user.is_some() {
            return Err(AppError::conflict(
                ResponseMessage::UniqueConstraintViolation,
            ));
        }

        let password_hash = hash_password(&dto.password)?;

        let user = self
            .db_client
            .create_user(
                &email,
                &password_hash,
                dto.display_name.trim(),
                None,
            )
            .await?;

        Ok(UserDto::from(user))
    }

    pub async fn login(
        &self,
        dto: LoginDto,
    ) -> Result<LoginResponseDto, AppError> {
        dto.validate().map_err(|_| {
            AppError::bad_request(ResponseMessage::BadRequest)
        })?;

        let email = dto.email.trim().to_lowercase();

        let user = self
            .db_client
            .find_user_by_email(&email)
            .await?
            .ok_or_else(|| {
                AppError::unauthorized(
                    ResponseMessage::WrongCredentials,
                )
            })?;

        if !user.is_active {
            return Err(AppError::unauthorized(
                ResponseMessage::WrongCredentials,
            ));
        }

        let password_is_valid = verify_password(
            &dto.password,
            &user.password_hash,
        )?;

        if !password_is_valid {
            return Err(AppError::unauthorized(
                ResponseMessage::WrongCredentials,
            ));
        }

        let token = create_access_token(user.id, self.config)?;

        Ok(LoginResponseDto {
            token,
            user: UserDto::from(user),
        })
    }

    pub async fn get_current_user(
        &self,
        user: UserDto,
    ) -> Result<CurrentUserResponseDto, AppError> {
        let authorization_service =
            AuthorizationService::new(self.db_client);

        let authorization = authorization_service
            .get_user_authorization(user.id)
            .await?;

        Ok(CurrentUserResponseDto {
            user,
            role: authorization.role_name,
            permissions: authorization.permissions,
        })
    }
}