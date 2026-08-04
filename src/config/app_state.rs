use crate::config::{
    config::Config,
    db_client::DbClient,
};


#[derive(Debug, Clone)]
pub struct AppState {
    pub config: Config,
    pub db_client: DbClient,
}