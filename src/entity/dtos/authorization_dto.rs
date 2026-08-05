use sqlx::FromRow;

#[derive(Debug, Clone, FromRow)]
pub struct AuthorizationInfo {
    pub role_name: Option<String>,
    pub permissions: Vec<String>,
}