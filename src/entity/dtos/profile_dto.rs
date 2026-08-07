use serde::Deserialize;
use validator::Validate;

#[derive(Debug, Clone, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct CreateProfileDto {
    pub email: Option<String>,
    pub location: Option<String>,

    #[validate(length(min = 2, max = 150))]
    pub full_name: String,

    #[validate(length(min = 2, max = 200))]
    pub professional_title: String,

    #[validate(length(min = 2))]
    pub short_bio: String,

    pub long_bio: Option<String>,
    pub primary_cta_text: Option<String>,
    pub secondary_cta_text: Option<String>,
    pub availability_status: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProfileDto {
    pub email: Option<String>,
    pub location: Option<String>,

    #[validate(length(min = 2, max = 150))]
    pub full_name: String,

    #[validate(length(min = 2, max = 200))]
    pub professional_title: String,

    #[validate(length(min = 2))]
    pub short_bio: String,

    pub long_bio: Option<String>,
    pub primary_cta_text: Option<String>,
    pub secondary_cta_text: Option<String>,
    pub availability_status: Option<String>,
}