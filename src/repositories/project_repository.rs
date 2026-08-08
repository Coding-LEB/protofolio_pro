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
            project_dto::{
                AddProjectSkillDto,
                CreateProjectDto,
                CreateProjectImageDto,
                CreateProjectLinkDto,
                CreateProjectVideoDto,
                ProjectFilterDto,
                UpdateProjectDto,
                UpdateProjectImageDto,
                UpdateProjectLinkDto,
                UpdateProjectSkillDto,
                UpdateProjectVideoDto,
            },
        },
        models::project::{
            Project,
            ProjectImage,
            ProjectLink,
            ProjectSkillDetails,
            ProjectVideo,
        },
        responses::pagination_response::{
            Pagination,
            PaginationResponse,
        },
    },
};

#[async_trait]
pub trait ProjectRepository {
    async fn create_project(
        &self,
        payload: CreateProjectDto,
    ) -> Result<Uuid, SqlxError>;

    async fn get_projects(
        &self,
        pagination_filter: FilterPaginationDto,
        project_filter: ProjectFilterDto,
    ) -> Result<PaginationResponse<Project>, SqlxError>;

    async fn get_project_by_id(
        &self,
        project_id: Uuid,
    ) -> Result<Option<Project>, SqlxError>;

    async fn update_project(
        &self,
        project_id: Uuid,
        payload: UpdateProjectDto,
    ) -> Result<bool, SqlxError>;

    async fn delete_project(
        &self,
        project_id: Uuid,
    ) -> Result<bool, SqlxError>;

    async fn create_project_image(
        &self,
        project_id: Uuid,
        payload: CreateProjectImageDto,
    ) -> Result<Uuid, SqlxError>;

    async fn get_project_images(
        &self,
        project_id: Uuid,
    ) -> Result<Vec<ProjectImage>, SqlxError>;

    async fn get_project_image_by_id(
        &self,
        project_id: Uuid,
        image_id: Uuid,
    ) -> Result<Option<ProjectImage>, SqlxError>;

    async fn update_project_image(
        &self,
        project_id: Uuid,
        image_id: Uuid,
        payload: UpdateProjectImageDto,
    ) -> Result<bool, SqlxError>;

    async fn delete_project_image(
        &self,
        project_id: Uuid,
        image_id: Uuid,
    ) -> Result<bool, SqlxError>;

    async fn create_project_video(
        &self,
        project_id: Uuid,
        video_id: &str,
        payload: CreateProjectVideoDto,
    ) -> Result<Uuid, SqlxError>;

    async fn get_project_videos(
        &self,
        project_id: Uuid,
    ) -> Result<Vec<ProjectVideo>, SqlxError>;

    async fn update_project_video(
        &self,
        project_id: Uuid,
        video_id: Uuid,
        extracted_video_id: &str,
        payload: UpdateProjectVideoDto,
    ) -> Result<bool, SqlxError>;

    async fn delete_project_video(
        &self,
        project_id: Uuid,
        video_id: Uuid,
    ) -> Result<bool, SqlxError>;

    async fn create_project_link(
        &self,
        project_id: Uuid,
        payload: CreateProjectLinkDto,
    ) -> Result<Uuid, SqlxError>;

    async fn get_project_links(
        &self,
        project_id: Uuid,
    ) -> Result<Vec<ProjectLink>, SqlxError>;

    async fn update_project_link(
        &self,
        project_id: Uuid,
        link_id: Uuid,
        payload: UpdateProjectLinkDto,
    ) -> Result<bool, SqlxError>;

    async fn delete_project_link(
        &self,
        project_id: Uuid,
        link_id: Uuid,
    ) -> Result<bool, SqlxError>;

    async fn add_project_skill(
        &self,
        project_id: Uuid,
        payload: AddProjectSkillDto,
    ) -> Result<bool, SqlxError>;

    async fn get_project_skills(
        &self,
        project_id: Uuid,
    ) -> Result<Vec<ProjectSkillDetails>, SqlxError>;

    async fn update_project_skill(
        &self,
        project_id: Uuid,
        skill_id: Uuid,
        payload: UpdateProjectSkillDto,
    ) -> Result<bool, SqlxError>;

    async fn delete_project_skill(
        &self,
        project_id: Uuid,
        skill_id: Uuid,
    ) -> Result<bool, SqlxError>;

    async fn get_projects_count(
        &self,
        project_filter: &ProjectFilterDto,
    ) -> Result<i64, SqlxError>;
}

#[async_trait]
impl ProjectRepository for DbClient {
    async fn create_project(
        &self,
        payload: CreateProjectDto,
    ) -> Result<Uuid, SqlxError> {
        sqlx::query_scalar(
            r#"
            INSERT INTO projects (
                slug,
                status,
                featured,
                display_order,
                title,
                short_description,
                full_description,
                role,
                challenge,
                solution,
                results,
                start_date,
                end_date,
                repository_url,
                live_url
            )
            VALUES (
                $1, $2, $3, $4, $5,
                $6, $7, $8, $9, $10,
                $11, $12, $13, $14, $15
            )
            RETURNING id
            "#,
        )
            .bind(payload.slug)
            .bind(payload.status)
            .bind(payload.featured)
            .bind(payload.display_order)
            .bind(payload.title)
            .bind(payload.short_description)
            .bind(payload.full_description)
            .bind(payload.role)
            .bind(payload.challenge)
            .bind(payload.solution)
            .bind(payload.results)
            .bind(payload.start_date)
            .bind(payload.end_date)
            .bind(payload.repository_url)
            .bind(payload.live_url)
            .fetch_one(&self.pool)
            .await
    }

    async fn get_projects(
        &self,
        pagination_filter: FilterPaginationDto,
        project_filter: ProjectFilterDto,
    ) -> Result<PaginationResponse<Project>, SqlxError> {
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
                    status,
                    featured,
                    display_order,
                    title,
                    short_description,
                    full_description,
                    role,
                    challenge,
                    solution,
                    results,
                    start_date,
                    end_date,
                    repository_url,
                    live_url,
                    created_at,
                    updated_at
                FROM projects
                WHERE 1 = 1
            "#,
        );

        apply_project_filter(
            &mut query_builder,
            &project_filter,
        );

        let items_count = self
            .get_projects_count(&project_filter)
            .await?;
        //endregion

        //region Order and Direction
        query_builder.push(" ORDER BY ");
        match pagination_filter.order_by.as_deref() {
            Some("slug") => query_builder.push("slug"),
            Some("title") => query_builder.push("title"),
            Some("status") => query_builder.push("status"),
            Some("featured") => query_builder.push("featured"),
            Some("displayOrder") => {
                query_builder.push("display_order")
            }
            Some("startDate") => query_builder.push("start_date"),
            Some("createdAt") => query_builder.push("created_at"),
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
            .build_query_as::<Project>()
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

    async fn get_project_by_id(
        &self,
        project_id: Uuid,
    ) -> Result<Option<Project>, SqlxError> {
        sqlx::query_as::<_, Project>(
            r#"
            SELECT
                id,
                slug,
                status,
                featured,
                display_order,
                title,
                short_description,
                full_description,
                role,
                challenge,
                solution,
                results,
                start_date,
                end_date,
                repository_url,
                live_url,
                created_at,
                updated_at
            FROM projects
            WHERE id = $1
            "#,
        )
            .bind(project_id)
            .fetch_optional(&self.pool)
            .await
    }

    async fn update_project(
        &self,
        project_id: Uuid,
        payload: UpdateProjectDto,
    ) -> Result<bool, SqlxError> {
        let result = sqlx::query(
            r#"
            UPDATE projects
            SET
                slug = $1,
                status = $2,
                featured = $3,
                display_order = $4,
                title = $5,
                short_description = $6,
                full_description = $7,
                role = $8,
                challenge = $9,
                solution = $10,
                results = $11,
                start_date = $12,
                end_date = $13,
                repository_url = $14,
                live_url = $15,
                updated_at = NOW()
            WHERE id = $16
            "#,
        )
            .bind(payload.slug)
            .bind(payload.status)
            .bind(payload.featured)
            .bind(payload.display_order)
            .bind(payload.title)
            .bind(payload.short_description)
            .bind(payload.full_description)
            .bind(payload.role)
            .bind(payload.challenge)
            .bind(payload.solution)
            .bind(payload.results)
            .bind(payload.start_date)
            .bind(payload.end_date)
            .bind(payload.repository_url)
            .bind(payload.live_url)
            .bind(project_id)
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    async fn delete_project(
        &self,
        project_id: Uuid,
    ) -> Result<bool, SqlxError> {
        let result = sqlx::query(
            r#"
            DELETE FROM projects
            WHERE id = $1
            "#,
        )
            .bind(project_id)
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    async fn create_project_image(
        &self,
        project_id: Uuid,
        payload: CreateProjectImageDto,
    ) -> Result<Uuid, SqlxError> {
        let mut transaction = self.pool.begin().await?;

        if payload.is_cover {
            sqlx::query(
                r#"
                    UPDATE project_images
                    SET is_cover = FALSE
                    WHERE project_id = $1
                      AND is_cover = TRUE
                "#,
            )
                .bind(project_id)
                .execute(&mut *transaction)
                .await?;
        }

        let image_id = sqlx::query_scalar(
            r#"
            INSERT INTO project_images (
                project_id,
                file_path,
                file_name,
                alt_text,
                display_order,
                is_cover,
                file_size,
                mime_type
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            RETURNING id
            "#,
        )
            .bind(project_id)
            .bind(payload.file_path)
            .bind(payload.file_name)
            .bind(payload.alt_text)
            .bind(payload.display_order)
            .bind(payload.is_cover)
            .bind(payload.file_size)
            .bind(payload.mime_type)
            .fetch_one(&mut *transaction)
            .await?;

        transaction.commit().await?;

        Ok(image_id)
    }

    async fn get_project_images(
        &self,
        project_id: Uuid,
    ) -> Result<Vec<ProjectImage>, SqlxError> {
        sqlx::query_as::<_, ProjectImage>(
            r#"
            SELECT
                id,
                project_id,
                file_path,
                file_name,
                alt_text,
                display_order,
                is_cover,
                file_size,
                mime_type,
                created_at
            FROM project_images
            WHERE project_id = $1
            ORDER BY is_cover DESC, display_order ASC, created_at ASC
            "#,
        )
            .bind(project_id)
            .fetch_all(&self.pool)
            .await
    }

    async fn get_project_image_by_id(
        &self,
        project_id: Uuid,
        image_id: Uuid,
    ) -> Result<Option<ProjectImage>, SqlxError> {
        sqlx::query_as::<_, ProjectImage>(
            r#"
                SELECT
                    id,
                    project_id,
                    file_path,
                    file_name,
                    alt_text,
                    display_order,
                    is_cover,
                    file_size,
                    mime_type,
                    created_at
                FROM project_images
                WHERE id = $1
                  AND project_id = $2
            "#,
        )
            .bind(image_id)
            .bind(project_id)
            .fetch_optional(&self.pool)
            .await
    }

    async fn update_project_image(
        &self,
        project_id: Uuid,
        image_id: Uuid,
        payload: UpdateProjectImageDto,
    ) -> Result<bool, SqlxError> {
        let mut transaction = self.pool.begin().await?;

        let image_exists = sqlx::query_scalar::<_, bool>(
            r#"
            SELECT EXISTS (
                SELECT 1
                FROM project_images
                WHERE id = $1
                  AND project_id = $2
            )
            "#,
        )
            .bind(image_id)
            .bind(project_id)
            .fetch_one(&mut *transaction)
            .await?;

        if !image_exists {
            transaction.rollback().await?;
            return Ok(false);
        }

        if payload.is_cover {
            sqlx::query(
                r#"
                UPDATE project_images
                SET is_cover = FALSE
                WHERE project_id = $1
                  AND id <> $2
                  AND is_cover = TRUE
                "#,
            )
                .bind(project_id)
                .bind(image_id)
                .execute(&mut *transaction)
                .await?;
        }

        sqlx::query(
            r#"
            UPDATE project_images
            SET
                alt_text = $1,
                display_order = $2,
                is_cover = $3
            WHERE id = $4
              AND project_id = $5
            "#,
        )
            .bind(payload.alt_text)
            .bind(payload.display_order)
            .bind(payload.is_cover)
            .bind(image_id)
            .bind(project_id)
            .execute(&mut *transaction)
            .await?;

        transaction.commit().await?;

        Ok(true)
    }

    async fn delete_project_image(
        &self,
        project_id: Uuid,
        image_id: Uuid,
    ) -> Result<bool, SqlxError> {
        let result = sqlx::query(
            r#"
            DELETE FROM project_images
            WHERE id = $1
              AND project_id = $2
            "#,
        )
            .bind(image_id)
            .bind(project_id)
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    async fn create_project_video(
        &self,
        project_id: Uuid,
        video_id: &str,
        payload: CreateProjectVideoDto,
    ) -> Result<Uuid, SqlxError> {
        sqlx::query_scalar(
            r#"
            INSERT INTO project_videos (
                project_id,
                url,
                video_id,
                title,
                display_order
            )
            VALUES ($1, $2, $3, $4, $5)
            RETURNING id
            "#,
        )
            .bind(project_id)
            .bind(payload.url)
            .bind(video_id)
            .bind(payload.title)
            .bind(payload.display_order)
            .fetch_one(&self.pool)
            .await
    }

    async fn get_project_videos(
        &self,
        project_id: Uuid,
    ) -> Result<Vec<ProjectVideo>, SqlxError> {
        sqlx::query_as::<_, ProjectVideo>(
            r#"
            SELECT
                id,
                project_id,
                url,
                video_id,
                title,
                display_order,
                created_at
            FROM project_videos
            WHERE project_id = $1
            ORDER BY display_order ASC, created_at ASC
            "#,
        )
            .bind(project_id)
            .fetch_all(&self.pool)
            .await
    }

    async fn update_project_video(
        &self,
        project_id: Uuid,
        video_id: Uuid,
        extracted_video_id: &str,
        payload: UpdateProjectVideoDto,
    ) -> Result<bool, SqlxError> {
        let result = sqlx::query(
            r#"
            UPDATE project_videos
            SET
                url = $1,
                video_id = $2,
                title = $3,
                display_order = $4
            WHERE id = $5
              AND project_id = $6
            "#,
        )
            .bind(payload.url)
            .bind(extracted_video_id)
            .bind(payload.title)
            .bind(payload.display_order)
            .bind(video_id)
            .bind(project_id)
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    async fn delete_project_video(
        &self,
        project_id: Uuid,
        video_id: Uuid,
    ) -> Result<bool, SqlxError> {
        let result = sqlx::query(
            r#"
            DELETE FROM project_videos
            WHERE id = $1
              AND project_id = $2
            "#,
        )
            .bind(video_id)
            .bind(project_id)
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    async fn create_project_link(
        &self,
        project_id: Uuid,
        payload: CreateProjectLinkDto,
    ) -> Result<Uuid, SqlxError> {
        sqlx::query_scalar(
            r#"
            INSERT INTO project_links (
                project_id,
                label,
                url,
                link_type,
                display_order
            )
            VALUES ($1, $2, $3, $4, $5)
            RETURNING id
            "#,
        )
            .bind(project_id)
            .bind(payload.label)
            .bind(payload.url)
            .bind(payload.link_type)
            .bind(payload.display_order)
            .fetch_one(&self.pool)
            .await
    }

    async fn get_project_links(
        &self,
        project_id: Uuid,
    ) -> Result<Vec<ProjectLink>, SqlxError> {
        sqlx::query_as::<_, ProjectLink>(
            r#"
            SELECT
                id,
                project_id,
                label,
                url,
                link_type,
                display_order
            FROM project_links
            WHERE project_id = $1
            ORDER BY display_order ASC, label ASC
            "#,
        )
            .bind(project_id)
            .fetch_all(&self.pool)
            .await
    }

    async fn update_project_link(
        &self,
        project_id: Uuid,
        link_id: Uuid,
        payload: UpdateProjectLinkDto,
    ) -> Result<bool, SqlxError> {
        let result = sqlx::query(
            r#"
            UPDATE project_links
            SET
                label = $1,
                url = $2,
                link_type = $3,
                display_order = $4
            WHERE id = $5
              AND project_id = $6
            "#,
        )
            .bind(payload.label)
            .bind(payload.url)
            .bind(payload.link_type)
            .bind(payload.display_order)
            .bind(link_id)
            .bind(project_id)
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    async fn delete_project_link(
        &self,
        project_id: Uuid,
        link_id: Uuid,
    ) -> Result<bool, SqlxError> {
        let result = sqlx::query(
            r#"
            DELETE FROM project_links
            WHERE id = $1
              AND project_id = $2
            "#,
        )
            .bind(link_id)
            .bind(project_id)
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    async fn add_project_skill(
        &self,
        project_id: Uuid,
        payload: AddProjectSkillDto,
    ) -> Result<bool, SqlxError> {
        let result = sqlx::query(
            r#"
            INSERT INTO project_skills (
                project_id,
                skill_id,
                display_order
            )
            VALUES ($1, $2, $3)
            ON CONFLICT (project_id, skill_id) DO NOTHING
            "#,
        )
            .bind(project_id)
            .bind(payload.skill_id)
            .bind(payload.display_order)
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    async fn get_project_skills(
        &self,
        project_id: Uuid,
    ) -> Result<Vec<ProjectSkillDetails>, SqlxError> {
        sqlx::query_as::<_, ProjectSkillDetails>(
            r#"
                SELECT
                    skills.id AS skill_id,
                    skills.slug,
                    skills.name,
                    skills.category,
                    skills.icon_name,
                    skills.proficiency_level,
                    project_skills.display_order
                FROM project_skills
                INNER JOIN skills
                    ON skills.id = project_skills.skill_id
                WHERE project_skills.project_id = $1
                ORDER BY project_skills.display_order ASC, skills.name ASC
            "#,
        )
            .bind(project_id)
            .fetch_all(&self.pool)
            .await
    }

    async fn update_project_skill(
        &self,
        project_id: Uuid,
        skill_id: Uuid,
        payload: UpdateProjectSkillDto,
    ) -> Result<bool, SqlxError> {
        let result = sqlx::query(
            r#"
                UPDATE project_skills
                SET display_order = $1
                WHERE project_id = $2
                  AND skill_id = $3
            "#,
        )
            .bind(payload.display_order)
            .bind(project_id)
            .bind(skill_id)
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    async fn delete_project_skill(
        &self,
        project_id: Uuid,
        skill_id: Uuid,
    ) -> Result<bool, SqlxError> {
        let result = sqlx::query(
            r#"
                DELETE FROM project_skills
                WHERE project_id = $1
                    AND skill_id = $2
            "#,
        )
            .bind(project_id)
            .bind(skill_id)
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    async fn get_projects_count(
        &self,
        project_filter: &ProjectFilterDto,
    ) -> Result<i64, SqlxError> {
        let mut query_builder = QueryBuilder::<Postgres>::new(
            "SELECT COUNT(*) FROM projects WHERE 1 = 1",
        );

        apply_project_filter(
            &mut query_builder,
            project_filter,
        );

        query_builder
            .build_query_scalar::<i64>()
            .fetch_one(&self.pool)
            .await
    }
}

fn apply_project_filter(
    query_builder: &mut QueryBuilder<Postgres>,
    project_filter: &ProjectFilterDto,
) {
    if let Some(search) = project_filter.search.as_deref() {
        let search_value = format!("%{search}%");

        query_builder
            .push(" AND (")
            .push("slug ILIKE ")
            .push_bind(search_value.clone())
            .push(" OR title ILIKE ")
            .push_bind(search_value.clone())
            .push(" OR short_description ILIKE ")
            .push_bind(search_value)
            .push(")");
    }

    if let Some(status) = project_filter.status.as_deref() {
        query_builder
            .push(" AND status = ")
            .push_bind(format!("{}", status));
    }

    if let Some(featured) = project_filter.featured {
        query_builder
            .push(" AND featured = ")
            .push_bind(featured);
    }
}