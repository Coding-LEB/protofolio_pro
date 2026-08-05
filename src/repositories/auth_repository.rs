use async_trait::async_trait;
use uuid::Uuid;

use crate::{
    config::db_client::DbClient,
    entity::models::user::User,
};

#[async_trait]
pub trait AuthRepository {
    async fn find_user_by_email(
        &self,
        email: &str,
    ) -> Result<Option<User>, sqlx::Error>;

    async fn create_user(
        &self,
        email: &str,
        password_hash: &str,
        display_name: &str,
        role_id: Option<Uuid>,
    ) -> Result<User, sqlx::Error>;

    async fn create_owner_if_missing(
        &self,
        email: &str,
        password_hash: &str,
        display_name: &str,
    ) -> Result<Option<User>, sqlx::Error>;
}

#[async_trait]
impl AuthRepository for DbClient {
    async fn create_owner_if_missing(
        &self,
        email: &str,
        password_hash: &str,
        display_name: &str,
    ) -> Result<Option<User>, sqlx::Error> {
        let user = sqlx::query_as::<_, User>(
            r#"
                INSERT INTO users (
                    email,
                    password_hash,
                    display_name,
                    role_id
                )
                SELECT
                    $1,
                    $2,
                    $3,
                    roles.id
                FROM roles
                WHERE roles.name = 'owner'
                ON CONFLICT (email) DO NOTHING
                RETURNING
                    id,
                    email,
                    password_hash,
                    display_name,
                    role_id,
                    avatar,
                    is_active,
                    created_at,
                    updated_at
            "#,
        )
            .bind(email)
            .bind(password_hash)
            .bind(display_name)
            .fetch_optional(&self.pool)
            .await?;

        Ok(user)
    }

    async fn find_user_by_email(
        &self,
        email: &str,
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
                WHERE email = $1
                LIMIT 1
            "#,
        )
            .bind(email)
            .fetch_optional(&self.pool)
            .await?;

        Ok(user)
    }

    async fn create_user(
        &self,
        email: &str,
        password_hash: &str,
        display_name: &str,
        role_id: Option<Uuid>,
    ) -> Result<User, sqlx::Error> {
        let user = sqlx::query_as::<_, User>(
            r#"
                INSERT INTO users (
                    email,
                    password_hash,
                    display_name,
                    role_id
                )
                VALUES ($1, $2, $3, $4)
                RETURNING
                    id,
                    email,
                    password_hash,
                    display_name,
                    role_id,
                    avatar,
                    is_active,
                    created_at,
                    updated_at
            "#,
        )
            .bind(email)
            .bind(password_hash)
            .bind(display_name)
            .bind(role_id)
            .fetch_one(&self.pool)
            .await?;

        Ok(user)
    }
}
