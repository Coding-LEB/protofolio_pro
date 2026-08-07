use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct Profile {
    pub id: Uuid,
    pub profile_key: String,
    pub avatar_path: Option<String>,
    pub cover_image_path: Option<String>,
    pub email: Option<String>,
    pub location: Option<String>,
    pub full_name: String,
    pub professional_title: String,
    pub short_bio: String,
    pub long_bio: Option<String>,
    pub primary_cta_text: Option<String>,
    pub secondary_cta_text: Option<String>,
    pub availability_status: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}