use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResponseMessage {
    ProcessComplete,
    CreatedSuccessfully,
    NotFound,
    ServerError,
    BadRequest,
    WrongCredentials,
    PermissionDenied,
    TokenNotProvided,
    InvalidToken,
    UserNoLongerExists,
    EmptyPassword,
    HashingError,
    InvalidHashFormat,
    DatabaseError,
    UniqueConstraintViolation,
    PasswordTooShort(usize),
    PasswordTooLong(usize),
    InvalidFileType,
    FileTooLarge,
    FileStorageError,
    InvalidYoutubeUrl,
    InvalidProjectStatus,
    InvalidProjectDates,
}

impl ResponseMessage {
    pub fn message(&self) -> String {
        match self {
            Self::ProcessComplete => {
                "Operation completed successfully.".to_string()
            }
            Self::CreatedSuccessfully => {
                "Record created successfully.".to_string()
            }
            Self::NotFound => {
                "Resource not found.".to_string()
            }
            Self::ServerError => {
                "An internal server error occurred.".to_string()
            }
            Self::BadRequest => {
                "The request is invalid.".to_string()
            }
            Self::WrongCredentials => {
                "Invalid email or password.".to_string()
            }
            Self::PermissionDenied => {
                "You do not have permission to perform this action.".to_string()
            }
            Self::TokenNotProvided => {
                "Authentication token was not provided.".to_string()
            }
            Self::InvalidToken => {
                "Authentication token is invalid or expired.".to_string()
            }
            Self::UserNoLongerExists => {
                "The user no longer exists.".to_string()
            }
            Self::EmptyPassword => {
                "Password cannot be empty.".to_string()
            }
            Self::HashingError => {
                "An error occurred while hashing the password.".to_string()
            }
            Self::InvalidHashFormat => {
                "The password hash format is invalid.".to_string()
            }
            Self::DatabaseError => {
                "A database error occurred.".to_string()
            }
            Self::UniqueConstraintViolation => {
                "This record already exists.".to_string()
            }
            Self::PasswordTooShort(minimum) => {
                format!(
                    "Password must be at least {} characters long.",
                    minimum
                )
            }
            Self::PasswordTooLong(maximum) => {
                format!(
                    "Password must not exceed {} characters.",
                    maximum
                )
            }
            Self::InvalidFileType => {
                "Invalid file type.".to_string()
            }
            Self::FileTooLarge => {
                "File size exceeds the allowed limit.".to_string()
            }
            Self::FileStorageError => {
                "Failed to store the file.".to_string()
            }
            Self::InvalidYoutubeUrl => {
                "A valid YouTube URL is required.".to_string()
            }
            Self::InvalidProjectStatus => {
                "Project status must be draft, published, or archived.".to_string()
            }
            Self::InvalidProjectDates => {
                "Project end date cannot be before start date.".to_string()
            }
        }
    }
}

impl fmt::Display for ResponseMessage {
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        formatter.write_str(&self.message())
    }
}

impl From<ResponseMessage> for String {
    fn from(message: ResponseMessage) -> Self {
        message.to_string()
    }
}