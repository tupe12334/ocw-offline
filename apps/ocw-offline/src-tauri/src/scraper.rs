use anyhow::Result;
use scraper::{Html, Selector};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CourseInfo {
    pub course_id: String,
    pub title: String,
    pub department: String,
    pub level: String,
    pub url: String,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContentItem {
    pub content_type: String,
    pub title: String,
    pub url: String,
}

/// Fetch and parse course catalog from MIT OCW
pub async fn fetch_course_catalog() -> Result<Vec<CourseInfo>> {
    let client = reqwest::Client::new();
    let response = client
        .get("https://ocw.mit.edu/search/")
        .send()
        .await?
        .text()
        .await?;

    let document = Html::parse_document(&response);
    let mut courses = Vec::new();

    // This is a simplified parser - you'll need to adjust selectors based on actual HTML structure
    let course_selector = Selector::parse(".course-item").unwrap();

    for element in document.select(&course_selector) {
        // Extract course information from HTML
        // This would need to be adapted to actual MIT OCW structure
        courses.push(CourseInfo {
            course_id: String::from("placeholder"),
            title: String::from("placeholder"),
            department: String::from("placeholder"),
            level: String::from("Undergraduate"),
            url: String::from("https://ocw.mit.edu"),
            description: None,
        });
    }

    Ok(courses)
}

/// Fetch course page and extract downloadable content
pub async fn fetch_course_content(course_url: &str) -> Result<Vec<ContentItem>> {
    let client = reqwest::Client::new();
    let response = client.get(course_url).send().await?.text().await?;

    let document = Html::parse_document(&response);
    let mut content = Vec::new();

    // Parse lecture videos, PDFs, etc.
    // This would need to be adapted to actual MIT OCW structure

    Ok(content)
}
