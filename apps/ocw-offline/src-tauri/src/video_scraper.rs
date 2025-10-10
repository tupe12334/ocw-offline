use anyhow::Result;
use regex::Regex;
use scraper::{Html, Selector};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoInfo {
    pub youtube_id: String,
    pub title: String,
    pub youtube_url: String,
    pub lecture_number: Option<u32>,
}

/// Detect if course has video galleries
pub async fn has_video_gallery(course_url: &str) -> Result<bool> {
    let client = reqwest::Client::new();
    let video_gallery_url = format!("{}/video_galleries/lecture-videos/", course_url.trim_end_matches('/'));

    let response = client
        .get(&video_gallery_url)
        .send()
        .await?;

    Ok(response.status().is_success())
}

/// Extract all videos from course video gallery pages
pub async fn extract_course_videos(course_url: &str) -> Result<Vec<VideoInfo>> {
    let client = reqwest::Client::new();
    let video_gallery_url = format!("{}/video_galleries/lecture-videos/", course_url.trim_end_matches('/'));

    let response = client
        .get(&video_gallery_url)
        .send()
        .await?;

    if !response.status().is_success() {
        return Ok(vec![]);
    }

    let html = response.text().await?;
    parse_video_gallery(&html).await
}

/// Parse video gallery HTML and extract video metadata
async fn parse_video_gallery(html: &str) -> Result<Vec<VideoInfo>> {
    let document = Html::parse_document(html);
    let mut videos = Vec::new();

    // Select all iframes with YouTube embeds
    let iframe_selector = Selector::parse("iframe[src*='youtube.com/embed']")
        .map_err(|e| anyhow::anyhow!("Failed to parse iframe selector: {:?}", e))?;

    for iframe in document.select(&iframe_selector) {
        if let Some(src) = iframe.value().attr("src") {
            if let Some(youtube_id) = extract_youtube_id(src) {
                // Try to find video title from nearby elements
                let title = find_video_title(&iframe, &document);

                // Parse lecture number from title
                let lecture_number = extract_lecture_number(&title);

                videos.push(VideoInfo {
                    youtube_id: youtube_id.clone(),
                    title,
                    youtube_url: format!("https://www.youtube.com/watch?v={}", youtube_id),
                    lecture_number,
                });
            }
        }
    }

    Ok(videos)
}

/// Extract YouTube video ID from iframe src URL
fn extract_youtube_id(iframe_src: &str) -> Option<String> {
    // YouTube IDs are exactly 11 characters: alphanumeric, underscore, or hyphen
    // Match must be followed by /, ?, &, or end of string to ensure exact length
    let re = Regex::new(r"youtube\.com/embed/([a-zA-Z0-9_-]{11})(?:[/?&]|$)").ok()?;

    re.captures(iframe_src)
        .and_then(|caps| caps.get(1))
        .map(|m| m.as_str().to_string())
        .filter(|id| id.len() == 11) // Validate length
}

/// Find video title from nearby HTML elements
fn find_video_title(iframe: &scraper::ElementRef, document: &Html) -> String {
    // Try to find title in various ways

    // Strategy 1: Look for h3 or h2 before the iframe
    if let Some(parent) = iframe.parent() {
        if let Some(parent_element) = parent.value().as_element() {
            // Try to find heading elements in the parent
            let heading_selectors = ["h3", "h2", "h4", "div.video-title"];

            for selector_str in &heading_selectors {
                if let Ok(selector) = Selector::parse(selector_str) {
                    // Search in parent's siblings and children
                    for elem in document.select(&selector) {
                        let text = elem.text().collect::<String>().trim().to_string();
                        if !text.is_empty() && text.len() < 200 {
                            return text;
                        }
                    }
                }
            }
        }
    }

    // Strategy 2: Look for aria-label or title attribute
    if let Some(title) = iframe.value().attr("title") {
        if !title.is_empty() && title != "YouTube video player" {
            return title.to_string();
        }
    }

    // Strategy 3: Default title
    "Video Lecture".to_string()
}

/// Extract lecture number from title (e.g., "Lecture 1: Introduction" -> Some(1))
fn extract_lecture_number(title: &str) -> Option<u32> {
    let re = Regex::new(r"(?i)lecture\s+(\d+)").ok()?;

    re.captures(title)
        .and_then(|caps| caps.get(1))
        .and_then(|m| m.as_str().parse::<u32>().ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_youtube_id() {
        // Valid YouTube IDs
        let id = extract_youtube_id("https://www.youtube.com/embed/dQw4w9WgXcQ");
        assert_eq!(id, Some("dQw4w9WgXcQ".to_string()));

        let id = extract_youtube_id("https://www.youtube.com/embed/abc123XYZ_-");
        assert_eq!(id, Some("abc123XYZ_-".to_string()));

        // Invalid URLs
        let id = extract_youtube_id("https://invalid.com/video");
        assert_eq!(id, None);

        let id = extract_youtube_id("https://www.youtube.com/embed/tooshort");
        assert_eq!(id, None);

        let id = extract_youtube_id("https://www.youtube.com/embed/waytoolongid");
        assert_eq!(id, None);
    }

    #[test]
    fn test_extract_lecture_number() {
        assert_eq!(extract_lecture_number("Lecture 1: Introduction"), Some(1));
        assert_eq!(extract_lecture_number("Lecture 24: Final Thoughts"), Some(24));
        assert_eq!(extract_lecture_number("lecture 5: Mid-term"), Some(5));
        assert_eq!(extract_lecture_number("No number here"), None);
        assert_eq!(extract_lecture_number("Session 1"), None); // Only matches "Lecture"
    }

    #[tokio::test]
    async fn test_parse_video_gallery() {
        let html = r#"
            <div>
                <h3>Lecture 1: Introduction to Algorithms</h3>
                <iframe src="https://www.youtube.com/embed/dQw4w9WgXcQ" title="YouTube video player"></iframe>
            </div>
            <div>
                <h3>Lecture 2: Sorting</h3>
                <iframe src="https://www.youtube.com/embed/abc123XYZ_-" title="YouTube video player"></iframe>
            </div>
        "#;

        let videos = parse_video_gallery(html).await.unwrap();
        assert_eq!(videos.len(), 2);

        assert_eq!(videos[0].youtube_id, "dQw4w9WgXcQ");
        assert_eq!(videos[0].youtube_url, "https://www.youtube.com/watch?v=dQw4w9WgXcQ");

        assert_eq!(videos[1].youtube_id, "abc123XYZ_-");
        assert_eq!(videos[1].youtube_url, "https://www.youtube.com/watch?v=abc123XYZ_-");
    }

    #[tokio::test]
    async fn test_parse_video_gallery_empty() {
        let html = r#"<div>No videos here</div>"#;
        let videos = parse_video_gallery(html).await.unwrap();
        assert_eq!(videos.len(), 0);
    }
}
