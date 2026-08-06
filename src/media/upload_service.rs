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

impl UploadService {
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