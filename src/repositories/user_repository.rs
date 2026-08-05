use async_trait::async_trait;
use uuid::Uuid;

use crate::{
    config::db_client::DbClient,
    entity::models::user::User,
};

#[async_trait]
pub trait UserRepository {
    async fn find_user_by_id(
        &self,
        user_id: Uuid,
    ) -> Result<Option<User>, sqlx::Error>;
}

#[async_trait]
impl UserRepository for DbClient {
    async fn find_user_by_id(
        &self,
        user_id: Uuid,
    ) -> Result<Option<User>, sqlx::Error> {
        let user = sqlx::query_as::<_, User>(
            r#"
            SELECT
                id,
                email,
                password_hash,
                display_name,
                role_id,
                avatar,
                is_active,
                created_at,
                updated_at
            FROM users
            WHERE id = $1
            LIMIT 1
            "#,
        )
            .bind(user_id)
            .fetch_optional(&self.pool)
            .await?;

        Ok(user)
    }
}