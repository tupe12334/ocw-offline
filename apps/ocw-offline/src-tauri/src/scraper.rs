use anyhow::Result;
use scraper::{Html, Selector};
use serde::{Deserialize, Serialize};
use serde_json::Value;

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

#[derive(Debug, Deserialize)]
struct ApiResponse {
    results: Vec<ApiCourse>,
    count: u32,
}

#[derive(Debug, Deserialize)]
struct ApiCourse {
    #[serde(default)]
    course_id: String,
    title: String,
    #[serde(default)]
    department: Vec<String>,
    #[serde(default)]
    level: Vec<String>,
    url: String,
    #[serde(default)]
    description: Option<String>,
}

/// Fetch course catalog from MIT OCW API
pub async fn fetch_course_catalog() -> Result<Vec<CourseInfo>> {
    let client = reqwest::Client::new();

    // Try API first
    match fetch_via_api(&client).await {
        Ok(courses) => return Ok(courses),
        Err(e) => {
            eprintln!("API fetch failed: {}, falling back to HTML scraping", e);
        }
    }

    // Fallback to HTML scraping
    fetch_via_html(&client).await
}

/// Fetch courses using MIT Open Learning API
async fn fetch_via_api(client: &reqwest::Client) -> Result<Vec<CourseInfo>> {
    let mut all_courses = Vec::new();
    let mut offset = 0;
    let limit = 100;

    // Fetch first batch to get total count
    let payload = serde_json::json!({
        "offset": offset,
        "limit": limit,
        "resource_type": ["course"],
        "platform": ["ocw"],
        "sortby": "id"
    });

    loop {
        let mut current_payload = payload.clone();
        if let Some(obj) = current_payload.as_object_mut() {
            obj.insert("offset".to_string(), serde_json::Value::Number(offset.into()));
        }

        eprintln!("Fetching courses with offset: {}", offset);

        let response = client
            .post("https://open.mit.edu/api/v0/search/")
            .json(&current_payload)
            .send()
            .await?;

        eprintln!("API response status: {}", response.status());

        if !response.status().is_success() {
            let error_body = response.text().await.unwrap_or_else(|_| "Could not read error body".to_string());
            eprintln!("API error body: {}", error_body);
            anyhow::bail!("API returned status with error: {}", error_body);
        }

        let response_text = response.text().await?;
        eprintln!("Got response, parsing JSON...");

        let api_response: ApiResponse = serde_json::from_str(&response_text)
            .map_err(|e| anyhow::anyhow!("JSON parse error: {}. Response was: {}", e, &response_text[..500.min(response_text.len())]))?;

        for api_course in api_response.results {
            all_courses.push(CourseInfo {
                course_id: api_course.course_id,
                title: api_course.title,
                department: api_course.department.join(", "),
                level: api_course.level.first().unwrap_or(&"Unknown".to_string()).clone(),
                url: api_course.url,
                description: api_course.description,
            });
        }

        offset += limit;

        // Break if we've fetched all courses or reached reasonable limit
        if all_courses.len() >= api_response.count as usize || all_courses.len() >= 500 {
            break;
        }
    }

    Ok(all_courses)
}

/// Fetch courses by scraping HTML (fallback)
async fn fetch_via_html(client: &reqwest::Client) -> Result<Vec<CourseInfo>> {
    let response = client
        .get("https://ocw.mit.edu/search/")
        .send()
        .await?
        .text()
        .await?;

    let document = Html::parse_document(&response);
    let mut courses = Vec::new();

    // Select course articles
    let article_selector = Selector::parse("article").unwrap();
    let link_selector = Selector::parse("a[href*='/courses/']").unwrap();
    let level_selector = Selector::parse("generic").unwrap();

    for article in document.select(&article_selector) {
        // Extract course link
        if let Some(link_elem) = article.select(&link_selector).next() {
            if let Some(href) = link_elem.value().attr("href") {
                let url = if href.starts_with("http") {
                    href.to_string()
                } else {
                    format!("https://ocw.mit.edu{}", href)
                };

                let title = link_elem.text().collect::<String>().trim().to_string();

                // Extract course ID and level from text
                let mut course_id = String::new();
                let mut level = String::from("Unknown");

                if let Some(text_elem) = article.select(&level_selector).next() {
                    let text = text_elem.text().collect::<String>();
                    let parts: Vec<&str> = text.split('|').collect();
                    if !parts.is_empty() {
                        course_id = parts[0].trim().to_string();
                    }
                    if parts.len() > 1 {
                        level = parts[1].trim().to_string();
                    }
                }

                courses.push(CourseInfo {
                    course_id,
                    title,
                    department: String::from("Various"),
                    level,
                    url,
                    description: None,
                });
            }
        }
    }

    Ok(courses)
}

/// Fetch course page and extract downloadable content
pub async fn fetch_course_content(course_url: &str) -> Result<Vec<ContentItem>> {
    let client = reqwest::Client::new();
    let response = client.get(course_url).send().await?.text().await?;

    let document = Html::parse_document(&response);
    let mut content = Vec::new();

    // Extract download link
    let download_selector = Selector::parse("a[href*='.zip']").unwrap();

    for link in document.select(&download_selector) {
        if let Some(href) = link.value().attr("href") {
            let url = if href.starts_with("http") {
                href.to_string()
            } else {
                format!("https://ocw.mit.edu{}", href)
            };

            content.push(ContentItem {
                content_type: String::from("zip"),
                title: String::from("Course Package"),
                url,
            });
        }
    }

    Ok(content)
}

/// Get direct download URL for a course
pub fn get_course_download_url(course_url: &str) -> String {
    // Extract course slug from URL like https://ocw.mit.edu/courses/14-44-energy-economics-spring-2007/
    let slug = course_url
        .trim_end_matches('/')
        .split('/')
        .last()
        .unwrap_or("");

    format!("https://ocw.mit.edu/courses/{}/{}.zip", slug, slug)
}
