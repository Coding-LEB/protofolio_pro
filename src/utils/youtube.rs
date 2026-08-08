use std::sync::LazyLock;

use regex::Regex;

static YOUTUBE_URL_PATTERN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)^(?:https?://)?(?:(?:www|m)\.)?(?:youtube\.com/(?:watch\?(?:[^#]*&)?v=|embed/|shorts/)([A-Za-z0-9_-]{11})|youtu\.be/([A-Za-z0-9_-]{11}))(?:[?&#].*)?$",
    )
        .expect("YouTube URL regex must be valid")
});
pub fn extract_youtube_video_id(
    url: &str,
) -> Option<String> {
    let captures = YOUTUBE_URL_PATTERN.captures(url)?;

    captures
        .get(1)
        .or_else(|| captures.get(2))
        .map(|video_id| video_id.as_str().to_string())
}