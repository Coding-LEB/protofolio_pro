use async_trait::async_trait;
use uuid::Uuid;

use crate::config::db_client::DbClient;
use crate::entity::dtos::authorization_dto::AuthorizationInfo;

#[async_trait]
pub trait AuthorizationRepository {
    async fn get_user_authorization(
        &self,
        user_id: Uuid,
    ) -> Result<Option<AuthorizationInfo>, sqlx::Error>;
}

#[async_trait]
impl AuthorizationRepository for DbClient {
    async fn get_user_authorization(
        &self,
        user_id: Uuid,
    ) -> Result<Option<AuthorizationInfo>, sqlx::Error> {
        let authorization = sqlx::query_as::<_, AuthorizationInfo>(
            r#"
                SELECT
                    roles.name AS role_name,
                    COALESCE(
                        ARRAY_AGG(permissions.name)
                        FILTER (WHERE permissions.name IS NOT NULL),
                        ARRAY[]::VARCHAR[]
                    ) AS permissions
                FROM users
                LEFT JOIN roles
                    ON roles.id = users.role_id
                LEFT JOIN role_permissions
                    ON role_permissions.role_id = roles.id
                LEFT JOIN permissions
                    ON permissions.id = role_permissions.permission_id
                WHERE users.id = $1
                GROUP BY roles.name
            "#,
        )
            .bind(user_id)
            .fetch_optional(&self.pool)
            .await?;

        Ok(authorization)
    }
}