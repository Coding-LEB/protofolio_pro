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
        models::role::Role,
        dtos::{
            role_dto::{
                CreateRoleDto,
                RolePermissionDto,
                UpdateRoleDto,
                UpdateRolePermissionDto,
                RoleFilterDto
            },
            filter_dto::FilterPaginationDto
        },
        responses::pagination_response::{Pagination, PaginationResponse}
    },
};

#[async_trait]
pub trait RoleRepository {
    async fn create_role(
        &self,
        payload: CreateRoleDto,
    ) -> Result<Uuid, SqlxError>;

    async fn get_roles(
        &self,
        pagination_filter: FilterPaginationDto,
        filter: RoleFilterDto,
    ) -> Result<PaginationResponse<Role>, SqlxError>;

    async fn get_role_count(
        &self,
        filter: RoleFilterDto,
    ) -> Result<i64, SqlxError>;

    async fn get_role_by_id(
        &self,
        role_id: Uuid,
    ) -> Result<Option<Role>, SqlxError>;

    async fn update_role(
        &self,
        role_id: Uuid,
        payload: UpdateRoleDto,
    ) -> Result<bool, SqlxError>;

    async fn delete_role(
        &self,
        role_id: Uuid,
    ) -> Result<bool, SqlxError>;

    async fn get_role_permissions(
        &self,
        role_id: Uuid,
    ) -> Result<Vec<RolePermissionDto>, SqlxError>;

    async fn update_role_permission(
        &self,
        role_id: Uuid,
        permission_id: Uuid,
        payload: UpdateRolePermissionDto,
    ) -> Result<bool, SqlxError>;
}

#[async_trait]
impl RoleRepository for DbClient {
    async fn create_role(
        &self,
        payload: CreateRoleDto,
    ) -> Result<Uuid, SqlxError> {
        let role_id = sqlx::query_scalar::<_, Uuid>(
            r#"
                INSERT INTO roles (name,description)
                VALUES ($1, $2)
                RETURNING id
            "#,
        )
            .bind(payload.name.trim())
            .bind(payload.description)
            .fetch_one(&self.pool)
            .await?;

        Ok(role_id)
    }

    async fn get_roles(
        &self,
        pagination_filter: FilterPaginationDto,
        filter: RoleFilterDto,
    ) -> Result<PaginationResponse<Role>, SqlxError> {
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
                    name,
                    description,
                    created_at
                FROM roles
                WHERE 1 = 1
            "#,
        );

        let items_count = self
            .get_role_count(filter.clone())
            .await?;

        apply_role_filter(&mut query_builder, &filter);
        //endregion

        //region Order and Direction
        query_builder.push(" ORDER BY ");
        match pagination_filter.order_by.as_deref() {
            Some("name") => query_builder.push("name"),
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
        let data = query_builder
            .build_query_as::<Role>()
            .fetch_all(&self.pool)
            .await?;

        let pagination = Pagination::new(
            page,
            limit,
            data.len(),
            items_count,
        );
        //endregion

        Ok(PaginationResponse::new(
            pagination,
            data,
        ))
    }

    async fn get_role_count(
        &self,
        filter: RoleFilterDto,
    ) -> Result<i64, SqlxError> {
        let mut query_builder = QueryBuilder::<Postgres>::new(
            r#"
                SELECT COUNT(*)
                FROM roles
                WHERE 1 = 1
            "#,
        );

        apply_role_filter(&mut query_builder, &filter);

        let row = query_builder
            .build()
            .fetch_one(&self.pool)
            .await?;

        let count = row.try_get::<i64, _>(0)?;

        Ok(count)
    }

    async fn get_role_by_id(
        &self,
        role_id: Uuid,
    ) -> Result<Option<Role>, SqlxError> {
        let role = sqlx::query_as::<_, Role>(
            r#"
                SELECT
                    id,
                    name,
                    description,
                    created_at
                FROM roles
                WHERE id = $1
                LIMIT 1
            "#,
        )
            .bind(role_id)
            .fetch_optional(&self.pool)
            .await?;

        Ok(role)
    }

    async fn update_role(
        &self,
        role_id: Uuid,
        payload: UpdateRoleDto,
    ) -> Result<bool, SqlxError> {
        let result = sqlx::query(
            r#"
                UPDATE roles
                SET
                    name = $1,
                    description = $2
                WHERE id = $3
            "#,
        )
            .bind(payload.name.trim())
            .bind(payload.description)
            .bind(role_id)
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    async fn delete_role(
        &self,
        role_id: Uuid,
    ) -> Result<bool, SqlxError> {
        let result = sqlx::query(
            r#"
                DELETE FROM roles
                WHERE id = $1
                AND name <> 'owner'
            "#,
        )
            .bind(role_id)
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    async fn get_role_permissions(
        &self,
        role_id: Uuid,
    ) -> Result<Vec<RolePermissionDto>, SqlxError> {
        let permissions = sqlx::query_as::<_, RolePermissionDto>(
            r#"
                SELECT
                    permissions.id AS permission_id,
                    permissions.name AS permission_name,
                    permissions.description AS permission_description,
                    CASE
                        WHEN role_permissions.role_id IS NULL
                        THEN FALSE
                        ELSE TRUE
                    END AS enabled
                FROM permissions
                LEFT JOIN role_permissions
                    ON role_permissions.permission_id = permissions.id
                    AND role_permissions.role_id = $1
                ORDER BY permissions.name ASC
            "#,
        )
            .bind(role_id)
            .fetch_all(&self.pool)
            .await?;

        Ok(permissions)
    }

    async fn update_role_permission(
        &self,
        role_id: Uuid,
        permission_id: Uuid,
        payload: UpdateRolePermissionDto,
    ) -> Result<bool, SqlxError> {
        if payload.enabled {
            sqlx::query(
                r#"
                    INSERT INTO role_permissions (
                        role_id,
                        permission_id
                    )
                    VALUES ($1, $2)
                    ON CONFLICT (role_id, permission_id)
                    DO NOTHING
                "#,
            )
                .bind(role_id)
                .bind(permission_id)
                .execute(&self.pool)
                .await?;
        } else {
            sqlx::query(
                r#"
                    DELETE FROM role_permissions
                    WHERE role_id = $1
                    AND permission_id = $2
                "#,
            )
                .bind(role_id)
                .bind(permission_id)
                .execute(&self.pool)
                .await?;
        }

        Ok(true)
    }
}

fn apply_role_filter(
    query_builder: &mut QueryBuilder<'_, Postgres>,
    filter: &RoleFilterDto,
) {
    if let Some(search) = &filter.search {
        let search = search.trim();

        if !search.is_empty() {
            query_builder
                .push(" AND name ILIKE ")
                .push_bind(format!("%{}%", search));
        }
    }
}