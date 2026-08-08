use std::path::Path;

use axum::extract::multipart::Field;
use tokio::{
    fs::{self, File},
    io::AsyncWriteExt,
};
use uuid::Uuid;

use crate::{
    media::upload_config::ALLOWED_IMAGE_TYPES,
    entity::responses::{
        app_error::AppError,
        response_message::ResponseMessage,
    },
};

pub struct UploadService;

#[derive(Debug, Clone)]
pub struct UploadedImage {
    pub file_path: String,
    pub file_name: String,
    pub file_size: i64,
    pub mime_type: String,
}

impl UploadService {
    pub async fn save_image(
        field: Field<'_>,
        directory: &str,
        max_size: usize,
    ) -> Result<String, AppError> {
        Ok(
            Self::save_image_with_metadata(
                field,
                directory,
                max_size,
            )
                .await?
                .file_path,
        )
    }

    pub async fn save_image_with_metadata(
        mut field: Field<'_>,
        directory: &str,
        max_size: usize,
    ) -> Result<UploadedImage, AppError> {
        let mime_type = field
            .content_type()
            .map(str::to_owned)
            .ok_or_else(|| {
                AppError::bad_request(
                    ResponseMessage::InvalidFileType,
                )
            })?;

        if !ALLOWED_IMAGE_TYPES.contains(&mime_type.as_str()) {
            return Err(AppError::bad_request(
                ResponseMessage::InvalidFileType,
            ));
        }

        let extension = Self::extension_from_content_type(
            &mime_type,
        )
            .ok_or_else(|| {
                AppError::bad_request(
                    ResponseMessage::InvalidFileType,
                )
            })?;

        fs::create_dir_all(directory)
            .await
            .map_err(|_| {
                AppError::internal(
                    ResponseMessage::FileStorageError,
                )
            })?;

        let file_name = format!(
            "{}.{}",
            Uuid::new_v4(),
            extension,
        );

        let file_path = Path::new(directory).join(&file_name);

        let mut file = File::create(&file_path)
            .await
            .map_err(|_| {
                AppError::internal(
                    ResponseMessage::FileStorageError,
                )
            })?;

        let mut total_size = 0usize;

        while let Some(chunk) = field.chunk().await.map_err(|_| {
            AppError::bad_request(
                ResponseMessage::FileStorageError,
            )
        })? {
            total_size += chunk.len();

            if total_size > max_size {
                let _ = fs::remove_file(&file_path).await;

                return Err(AppError::bad_request(
                    ResponseMessage::FileTooLarge,
                ));
            }

            file.write_all(&chunk)
                .await
                .map_err(|_| {
                    AppError::internal(
                        ResponseMessage::FileStorageError,
                    )
                })?;
        }

        file.flush()
            .await
            .map_err(|_| {
                AppError::internal(
                    ResponseMessage::FileStorageError,
                )
            })?;

        Ok(UploadedImage {
            file_path: file_path
                .to_string_lossy()
                .replace('\\', "/"),
            file_name,
            file_size: total_size as i64,
            mime_type,
        })
    }

    /*
    pub async fn save_image(
        mut field: Field<'_>,
        directory: &str,
        max_size: usize,
    ) -> Result<String, AppError> {
        let content_type = field
            .content_type()
            .ok_or_else(|| {
                AppError::bad_request(
                    ResponseMessage::InvalidFileType,
                )
            })?;

        if !ALLOWED_IMAGE_TYPES
            .contains(&content_type)
        {
            return Err(AppError::bad_request(
                ResponseMessage::InvalidFileType,
            ));
        }

        let extension = Self::extension_from_content_type(
            content_type,
        )
            .ok_or_else(|| {
                AppError::bad_request(
                    ResponseMessage::InvalidFileType,
                )
            })?;

        fs::create_dir_all(directory)
            .await
            .map_err(|_| {
                AppError::internal(
                    ResponseMessage::FileStorageError,
                )
            })?;

        let file_name = format!(
            "{}.{}",
            Uuid::new_v4(),
            extension
        );

        let file_path = Path::new(directory)
            .join(&file_name);

        let mut file = File::create(&file_path)
            .await
            .map_err(|_| {
                AppError::internal(
                    ResponseMessage::FileStorageError,
                )
            })?;

        let mut total_size = 0usize;

        while let Some(chunk) = field.chunk().await.map_err(|_| {
            AppError::bad_request(
                ResponseMessage::FileStorageError,
            )
        })? {
            total_size += chunk.len();

            if total_size > max_size {
                let _ = fs::remove_file(&file_path).await;

                return Err(AppError::bad_request(
                    ResponseMessage::FileTooLarge,
                ));
            }

            file.write_all(&chunk)
                .await
                .map_err(|_| {
                    AppError::internal(
                        ResponseMessage::FileStorageError,
                    )
                })?;
        }

        file.flush()
            .await
            .map_err(|_| {
                AppError::internal(
                    ResponseMessage::FileStorageError,
                )
            })?;

        Ok(file_path
            .to_string_lossy()
            .replace('\\', "/"))
    }
    */

    fn extension_from_content_type(
        content_type: &str,
    ) -> Option<&'static str> {
        match content_type {
            "image/jpeg" => Some("jpg"),
            "image/png" => Some("png"),
            "image/webp" => Some("webp"),
            "image/gif" => Some("gif"),
            _ => None,
        }
    }
}