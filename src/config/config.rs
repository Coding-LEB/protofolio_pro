use std::env;

#[derive(Debug, Clone)]
pub struct Config {
    pub database_url: String,
    pub jwt_secret: String,
    pub jwt_maxage: i64,
    pub port: u16,
    pub backend_base_url: String,
    pub frontend_base_url: String,
    pub initial_owner_email: String,
    pub initial_owner_password: String,
    pub initial_owner_display_name: String,
}

impl Config {
    pub fn from_env() -> Self {
        let database_url = env::var("DATABASE_URL")
            .expect("DATABASE_URL must be set");

        let jwt_secret = env::var("JWT_SECRET_KEY")
            .expect("JWT_SECRET_KEY must be set");

        let jwt_maxage = env::var("JWT_MAXAGE")
            .expect("JWT_MAXAGE must be set")
            .parse::<i64>()
            .expect("JWT_MAXAGE must be a valid integer");

        let port = env::var("PORT")
            .unwrap_or_else(|_| "8000".to_string())
            .parse::<u16>()
            .expect("PORT must be a valid u16 number");

        let backend_base_url = env::var("BACKEND_BASE_URL")
            .expect("BACKEND_BASE_URL must be set");

        let frontend_base_url = env::var("FRONTEND_BASE_URL")
            .expect("FRONTEND_BASE_URL must be set");

        let initial_owner_email = env::var("INITIAL_OWNER_EMAIL")
            .expect("INITIAL_OWNER_EMAIL must be set");

        let initial_owner_password = env::var("INITIAL_OWNER_PASSWORD")
            .expect("INITIAL_OWNER_PASSWORD must be set");

        let initial_owner_display_name = env::var("INITIAL_OWNER_DISPLAY_NAME")
            .expect("INITIAL_OWNER_DISPLAY_NAME must be set");

        Self {
            database_url,
            jwt_secret,
            jwt_maxage,
            port,
            backend_base_url,
            frontend_base_url,
            initial_owner_email,
            initial_owner_password,
            initial_owner_display_name,
        }
    }
}