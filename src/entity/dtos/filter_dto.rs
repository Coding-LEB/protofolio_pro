use serde::{
    de::Error,
    Deserialize,
    Deserializer,
    Serialize,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FilterPaginationDto {
    #[serde(
        default,
        deserialize_with = "deserialize_optional_u32"
    )]
    pub page: Option<u32>,

    #[serde(
        default,
        deserialize_with = "deserialize_optional_u32"
    )]
    pub limit: Option<u32>,

    pub order_by: Option<String>,
    pub order_direction: Option<String>,
}

fn deserialize_optional_u32<'de, D>(
    deserializer: D,
) -> Result<Option<u32>, D::Error>
where
    D: Deserializer<'de>,
{
    let value = Option::<String>::deserialize(deserializer)?;

    value
        .map(|value| {
            value
                .parse::<u32>()
                .map_err(D::Error::custom)
        })
        .transpose()
}