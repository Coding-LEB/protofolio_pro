use crate::{
    config::{
        config::Config,
        db_client::DbClient,
    },
    repositories::auth_repository::AuthRepository,
    utils::password::hash_password,
};
use crate::entity::responses::app_error::AppError;
use crate::entity::responses::response_message::ResponseMessage;

pub async fn ensure_initial_owner(
    config: &Config,
    db_client: &DbClient,
) -> Result<(), AppError> {
    let email = config
        .initial_owner_email
        .trim()
        .to_lowercase();

    let existing_user = db_client
        .find_user_by_email(&email)
        .await?;

    if existing_user.is_some() {
        println!("Initial owner already exists.");
        return Ok(());
    }

    let password_hash = hash_password(
        &config.initial_owner_password,
    )?;

    let owner = db_client
        .create_owner_if_missing(
            &email,
            &password_hash,
            config.initial_owner_display_name.trim(),
        )
        .await?
        .ok_or_else(|| {
            AppError::internal(
                ResponseMessage::DatabaseError,
            )
        })?;

    println!(
        "Initial owner created successfully: {}",
        owner.email
    );

    Ok(())
}