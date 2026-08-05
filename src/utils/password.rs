use argon2::{
    Argon2,
    PasswordHash,
    PasswordHasher,
    PasswordVerifier,
    password_hash::{
        Error as PasswordHashError,
        SaltString,
        rand_core::OsRng,
    },
};

use crate::entity::responses::{
    app_error::AppError,
    response_message::ResponseMessage,
};


//region Max and Min Password And Validation
const MIN_PASSWORD_LENGTH: usize = 8;
const MAX_PASSWORD_LENGTH: usize = 128;

fn validate_password(password: &str) -> Result<(), AppError> {
    if password.is_empty() {
        return Err(AppError::bad_request(
            ResponseMessage::EmptyPassword,
        ));
    }

    let password_length = password.chars().count();

    if password_length < MIN_PASSWORD_LENGTH {
        return Err(AppError::bad_request(
            ResponseMessage::PasswordTooShort(MIN_PASSWORD_LENGTH),
        ));
    }

    if password_length > MAX_PASSWORD_LENGTH {
        return Err(AppError::bad_request(
            ResponseMessage::PasswordTooLong(MAX_PASSWORD_LENGTH),
        ));
    }

    Ok(())
}
//endregion

//region Methods
pub fn hash_password(password: &str) -> Result<String, AppError> {
    validate_password(password)?;

    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();

    let password_hash = argon2
        .hash_password(password.as_bytes(), &salt)
        .map_err(|_| {
            AppError::internal(ResponseMessage::HashingError)
        })?
        .to_string();

    Ok(password_hash)
}

pub fn verify_password(
    password: &str,
    password_hash: &str,
) -> Result<bool, AppError> {
    validate_password(password)?;

    let parsed_hash = PasswordHash::new(password_hash)
        .map_err(|_| {
            AppError::internal(ResponseMessage::InvalidHashFormat)
        })?;

    let argon2 = Argon2::default();

    match argon2.verify_password(password.as_bytes(), &parsed_hash) {
        Ok(()) => Ok(true),
        Err(PasswordHashError::Password) => Ok(false),
        Err(_) => Err(AppError::internal(
            ResponseMessage::HashingError,
        )),
    }
}
//endregion

//region Test
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_and_verify_password_successfully() {
        let password = "StrongPassword@123";
        let password_hash = hash_password(password)
            .expect("Password hashing should succeed");

        assert_ne!(password_hash, password);

        let is_valid = verify_password(password, &password_hash)
            .expect("Password verification should succeed");

        assert!(is_valid);
    }

    #[test]
    fn reject_wrong_password() {
        let password_hash = hash_password("StrongPassword@123")
            .expect("Password hashing should succeed");

        let is_valid = verify_password(
            "WrongPassword@123",
            &password_hash,
        )
            .expect("Password verification should return false");

        assert!(!is_valid);
    }

    #[test]
    fn reject_short_password() {
        let result = hash_password("short");

        assert!(result.is_err());
    }

    #[test]
    fn reject_empty_password() {
        let result = hash_password("");

        assert!(result.is_err());
    }
}
//endregion