use std::{fs, io};

pub const AVATARS_DIRECTORY: &str = "uploads/avatars";
pub const PROJECTS_DIRECTORY: &str = "uploads/projects";
pub const PROFILE_DIRECTORY: &str = "uploads/profile";

pub const MAX_AVATAR_SIZE: usize = 5 * 1024 * 1024; // 5MB
pub const MAX_PROJECT_IMAGE_SIZE: usize = 10 * 1024 * 1024; // 10MB
pub const MAX_COVER_IMAGE_SIZE: usize = 10 * 1024 * 1024; // 10MB


pub const ALLOWED_IMAGE_TYPES: [&str; 4] = [
    "image/jpeg",
    "image/png",
    "image/webp",
    "image/gif",
];

pub fn ensure_upload_directories() -> io::Result<()> {
    fs::create_dir_all(AVATARS_DIRECTORY)?;
    fs::create_dir_all(PROJECTS_DIRECTORY)?;
    fs::create_dir_all(PROFILE_DIRECTORY)?;

    Ok(())
}
