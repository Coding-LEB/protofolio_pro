use async_trait::async_trait;
use sqlx::{
    Error as SqlxError,
    Postgres,
    QueryBuilder,
    Row,
};
use uuid::Uuid;

use crate::{
    config::db_client::DbClient,
    entity::{
        dtos::{
            filter_dto::FilterPaginationDto,
            user_dto::{
                UpdateUserDto,
                UserFilterDto,
            },
        },
        models::user::User,
    },
};
use crate::entity::dtos::user_dto::UserDto;
use crate::entity::responses::pagination_response::{Pagination, PaginationResponse};

#[async_trait]
pub trait UserRepository {
    async fn find_user_by_id(
        &self,
        user_id: Uuid,
    ) -> Result<Option<User>, SqlxError>;

    async fn get_users(
        &self,
        pagination_filter: FilterPaginationDto,
        user_filter: UserFilterDto,
    ) -> Result<PaginationResponse<UserDto>, SqlxError>;

    async fn get_user_count(
        &self,
        user_filter: UserFilterDto,
    ) -> Result<i64, SqlxError>;

    async fn update_user(
        &self,
        user_id: Uuid,
        payload: UpdateUserDto,
    ) -> Result<bool, SqlxError>;

    async fn update_user_role(
        &self,
        user_id: Uuid,
        role_id: Uuid,
    ) -> Result<bool, SqlxError>;

    async fn update_user_status(
        &self,
        user_id: Uuid,
        is_active: bool,
    ) -> Result<bool, SqlxError>;

    async fn reset_user_password(
        &self,
        user_id: Uuid,
        password_hash: &str,
    ) -> Result<bool, SqlxError>;

    async fn delete_user(
        &self,
        user_id: Uuid,
    ) -> Result<bool, SqlxError>;

    async fn update_user_avatar(
        &self,
        user_id: Uuid,
        avatar_path: &str,
    ) -> Result<bool, SqlxError>;
}

#[async_trait]
impl UserRepository for DbClient {
    async fn find_user_by_id(
        &self,
        user_id: Uuid,
    ) -> Result<Option<User>, SqlxError> {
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

    async fn get_users(
        &self,
        pagination_filter: FilterPaginationDto,
        user_filter: UserFilterDto,
    ) -> Result<PaginationResponse<UserDto>, SqlxError> {
        //region Page and Limit
        let page = pagination_filter.page.unwrap_or(1).max(1);
        let limit = pagination_filter.limit.unwrap_or(0).max(0);
        let offset = (page - 1) * limit;
        //endregion

        //region Query, Count and Apply Filter
        let mut query_builder = QueryBuilder::<Postgres>::new(
            r#"
                SELECT
                    id,
                    email,
                    display_name,
                    role_id,
                    avatar,
                    is_active,
                    created_at,
                    updated_at
                FROM users
                WHERE 1 = 1
            "#,
        );

        let items_count = self
            .get_user_count(user_filter.clone())
            .await?;

        apply_user_filter(
            &mut query_builder,
            &user_filter,
        );
        //endregion

        //region Order and Direction
        query_builder.push(" ORDER BY ");
        match pagination_filter.order_by.as_deref() {
            Some("email") => query_builder.push("email"),
            Some("displayName") => query_builder.push("display_name"),
            Some("isActive") => query_builder.push("is_active"),
            Some("createdAt") => query_builder.push("created_at"),
            _ => query_builder.push("created_at"),
        };

        match pagination_filter.order_direction.as_deref() {
            Some("asc") => query_builder.push(" ASC "),
            _ => query_builder.push(" DESC "),
        };
        //endregion

        //region Limit
        if limit > 0 {
            query_builder
                .push(" LIMIT ")
                .push_bind(i64::from(limit))
                .push(" OFFSET ")
                .push_bind(i64::from(offset));
        }
        //endregion

        //region Build Data
        let users = query_builder
            .build_query_as::<UserDto>()
            .fetch_all(&self.pool)
            .await?;

        let pagination = Pagination::new(
            page,
            limit,
            users.len(),
            items_count,
        );
        //endregion

        Ok(PaginationResponse::new(
            pagination,
            users,
        ))
    }

    async fn get_user_count(
        &self,
        user_filter: UserFilterDto,
    ) -> Result<i64, SqlxError> {
        let mut query_builder = QueryBuilder::<Postgres>::new(
            r#"
                SELECT COUNT(*)
                FROM users
                WHERE 1 = 1
            "#,
        );

        apply_user_filter(
            &mut query_builder,
            &user_filter,
        );

        let row = query_builder
            .build()
            .fetch_one(&self.pool)
            .await?;

        let count = row.try_get::<i64, _>(0)?;

        Ok(count)
    }

    async fn update_user(
        &self,
        user_id: Uuid,
        payload: UpdateUserDto,
    ) -> Result<bool, SqlxError> {
        let result = sqlx::query(
            r#"
                UPDATE users SET
                    display_name = $1,
                    avatar = $2,
                    updated_at = NOW()
                WHERE id = $3
            "#,
        )
            .bind(payload.display_name)
            .bind(payload.avatar)
            .bind(user_id)
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    async fn update_user_role(
        &self,
        user_id: Uuid,
        role_id: Uuid,
    ) -> Result<bool, SqlxError> {
        let result = sqlx::query(
            r#"
                UPDATE users
                SET
                    role_id = $1,
                    updated_at = NOW()
                WHERE id = $2
            "#,
        )
            .bind(role_id)
            .bind(user_id)
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    async fn update_user_status(
        &self,
        user_id: Uuid,
        is_active: bool,
    ) -> Result<bool, SqlxError> {
        let result = sqlx::query(
            r#"
                UPDATE users
                SET
                    is_active = $1,
                    updated_at = NOW()
                WHERE id = $2
            "#,
        )
            .bind(is_active)
            .bind(user_id)
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    async fn reset_user_password(
        &self,
        user_id: Uuid,
        password_hash: &str,
    ) -> Result<bool, SqlxError> {
        let result = sqlx::query(
            r#"
                UPDATE users
                SET
                    password_hash = $1,
                    updated_at = NOW()
                WHERE id = $2
            "#,
        )
            .bind(password_hash)
            .bind(user_id)
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    async fn delete_user(
        &self,
        user_id: Uuid,
    ) -> Result<bool, SqlxError> {
        let result = sqlx::query(
            r#"
            DELETE FROM users
            WHERE id = $1
            "#,
        )
            .bind(user_id)
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    async fn update_user_avatar(
        &self,
        user_id: Uuid,
        avatar_path: &str,
    ) -> Result<bool, SqlxError> {
        let result = sqlx::query(
            r#"
                UPDATE users SET
                    avatar = $1,
                    updated_at = NOW()
                WHERE id = $2
            "#,
        )
            .bind(avatar_path)
            .bind(user_id)
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }
}

fn apply_user_filter(
    query_builder: &mut QueryBuilder<'_, Postgres>,
    filter: &UserFilterDto,
) {
    if let Some(search) = &filter.search {
        let search = search.trim();

        if !search.is_empty() {
            let pattern = format!("%{}%", search);

            query_builder
                .push(" AND (email ILIKE ")
                .push_bind(pattern.clone())
                .push(" OR display_name ILIKE ")
                .push_bind(pattern)
                .push(")");
        }
    }

    if let Some(is_active) = filter.is_active {
        query_builder
            .push(" AND is_active = ")
            .push_bind(is_active);
    }

    if let Some(role_id) = filter.role_id {
        query_builder
            .push(" AND role_id = ")
            .push_bind(role_id);
    }
}