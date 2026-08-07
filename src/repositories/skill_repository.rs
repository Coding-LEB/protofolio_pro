use async_trait::async_trait;
use sqlx::{
    Error as SqlxError,
    Postgres,
    QueryBuilder,
};
use uuid::Uuid;

use crate::{
    config::db_client::DbClient,
    entity::{
        dtos::{
            filter_dto::FilterPaginationDto,
            skill_dto::{
                CreateSkillDto,
                SkillFilterDto,
                UpdateSkillDto,
            },
        },
        models::skill::Skill,
        responses::{
            pagination_response::{
                Pagination,
                PaginationResponse,
            },
        },
    },
};

#[async_trait]
pub trait SkillRepository {
    async fn create_skill(
        &self,
        payload: CreateSkillDto,
    ) -> Result<Uuid, SqlxError>;

    async fn get_skills(
        &self,
        pagination_filter: FilterPaginationDto,
        skill_filter: SkillFilterDto,
    ) -> Result<PaginationResponse<Skill>, SqlxError>;

    async fn get_skill_by_id(
        &self,
        skill_id: Uuid,
    ) -> Result<Option<Skill>, SqlxError>;

    async fn update_skill(
        &self,
        skill_id: Uuid,
        payload: UpdateSkillDto,
    ) -> Result<bool, SqlxError>;

    async fn update_skill_visibility(
        &self,
        skill_id: Uuid,
        is_visible: bool,
    ) -> Result<bool, SqlxError>;

    async fn delete_skill(
        &self,
        skill_id: Uuid,
    ) -> Result<bool, SqlxError>;

    async fn get_skills_count(
        &self,
        skill_filter: &SkillFilterDto,
    ) -> Result<i64, SqlxError>;
}

#[async_trait]
impl SkillRepository for DbClient {
    async fn create_skill(
        &self,
        payload: CreateSkillDto,
    ) -> Result<Uuid, SqlxError> {
        let skill_id = sqlx::query_scalar!(
            r#"
            INSERT INTO skills (
                slug,
                name,
                category,
                icon_name,
                proficiency_level,
                display_order,
                is_visible
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            RETURNING id
            "#,
            payload.slug,
            payload.name,
            payload.category,
            payload.icon_name,
            payload.proficiency_level,
            payload.display_order,
            payload.is_visible,
        )
            .fetch_one(&self.pool)
            .await?;

        Ok(skill_id)
    }

    async fn get_skills(
        &self,
        pagination_filter: FilterPaginationDto,
        skill_filter: SkillFilterDto,
    ) -> Result<PaginationResponse<Skill>, SqlxError> {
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
                    slug,
                    name,
                    category,
                    icon_name,
                    proficiency_level,
                    display_order,
                    is_visible
                FROM skills
                WHERE 1 = 1
            "#,
        );

        let items_count = self.get_skills_count(&skill_filter).await?;

        apply_skill_filter(&mut query_builder, &skill_filter);
        //endregion

        //region Order and Direction
        query_builder.push(" ORDER BY ");

        match pagination_filter.order_by.as_deref() {
            Some("slug") => query_builder.push("slug"),
            Some("name") => query_builder.push("name"),
            Some("category") => query_builder.push("category"),
            Some("proficiencyLevel") => query_builder.push("proficiency_level"),
            Some("isVisible") => query_builder.push("is_visible"),
            Some("displayOrder") => query_builder.push("display_order"),
            _ => query_builder.push("display_order"),
        };

        match pagination_filter.order_direction.as_deref() {
            Some("desc") => query_builder.push(" DESC "),
            _ => query_builder.push(" ASC "),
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
            .build_query_as::<Skill>()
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

    async fn get_skill_by_id(
        &self,
        skill_id: Uuid,
    ) -> Result<Option<Skill>, SqlxError> {
        let skill = sqlx::query_as!(
            Skill,
            r#"
            SELECT
                id,
                slug,
                name,
                category,
                icon_name,
                proficiency_level,
                display_order,
                is_visible
            FROM skills
            WHERE id = $1
            "#,
            skill_id
        )
            .fetch_optional(&self.pool)
            .await?;

        Ok(skill)
    }

    async fn update_skill(
        &self,
        skill_id: Uuid,
        payload: UpdateSkillDto,
    ) -> Result<bool, SqlxError> {
        let result = sqlx::query!(
            r#"
            UPDATE skills
            SET
                slug = $1,
                name = $2,
                category = $3,
                icon_name = $4,
                proficiency_level = $5,
                display_order = $6,
                is_visible = $7
            WHERE id = $8
            "#,
            payload.slug,
            payload.name,
            payload.category,
            payload.icon_name,
            payload.proficiency_level,
            payload.display_order,
            payload.is_visible,
            skill_id,
        )
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    async fn update_skill_visibility(
        &self,
        skill_id: Uuid,
        is_visible: bool,
    ) -> Result<bool, SqlxError> {
        let result = sqlx::query!(
            r#"
            UPDATE skills
            SET is_visible = $1
            WHERE id = $2
            "#,
            is_visible,
            skill_id,
        )
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    async fn delete_skill(
        &self,
        skill_id: Uuid,
    ) -> Result<bool, SqlxError> {
        let result = sqlx::query!(
            r#"
            DELETE FROM skills
            WHERE id = $1
            "#,
            skill_id,
        )
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    async fn get_skills_count(
        &self,
        skill_filter: &SkillFilterDto,
    ) -> Result<i64, SqlxError> {
        let mut query_builder = QueryBuilder::<Postgres>::new(
            "SELECT COUNT(*) FROM skills WHERE 1 = 1",
        );

        apply_skill_filter(&mut query_builder, skill_filter);

        query_builder
            .build_query_scalar::<i64>()
            .fetch_one(&self.pool)
            .await
    }
}

fn apply_skill_filter(
    query_builder: &mut QueryBuilder<Postgres>,
    skill_filter: &SkillFilterDto,
) {
    if let Some(search) = skill_filter.search.as_deref() {
        let search_value = format!("%{search}%");

        query_builder
            .push(" AND (")
            .push("slug ILIKE ")
            .push_bind(search_value.clone())
            .push(" OR name ILIKE ")
            .push_bind(search_value.clone())
            .push(" OR category ILIKE ")
            .push_bind(search_value)
            .push(")");
    }

    if let Some(category) = skill_filter.category.as_deref() {
        query_builder
            .push(" AND category = ")
            .push_bind(format!("{}", category));
    }

    if let Some(is_visible) = skill_filter.is_visible {
        query_builder
            .push(" AND is_visible = ")
            .push_bind(is_visible);
    }
}