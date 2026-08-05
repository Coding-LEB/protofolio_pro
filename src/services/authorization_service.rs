use uuid::Uuid;

use crate:: config::db_client::DbClient;
use crate::entity::dtos::authorization_dto::AuthorizationInfo;
use crate::entity::responses::app_error::AppError;
use crate::entity::responses::response_message::ResponseMessage;
use crate::repositories::authorization_repository::AuthorizationRepository;

pub struct AuthorizationService<'a> {
    db_client: &'a DbClient,
}

impl<'a> AuthorizationService<'a> {
    pub fn new(db_client: &'a DbClient) -> Self {
        Self { db_client }
    }

    pub async fn get_user_authorization(
        &self,
        user_id: Uuid,
    ) -> Result<AuthorizationInfo, AppError> {
        self.db_client
            .get_user_authorization(user_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found(
                    ResponseMessage::NotFound,
                )
            })
    }

    pub async fn has_permission(
        &self,
        user_id: Uuid,
        required_permission: &str,
    ) -> Result<bool, AppError> {
        let authorization = self
            .get_user_authorization(user_id)
            .await?;

        Ok(authorization
            .permissions
            .iter()
            .any(|permission| {
                permission == required_permission
            }))
    }
}