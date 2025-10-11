use anyhow::Result;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, SqlitePool};
use sqlx::sqlite::SqliteConnectOptions;
use std::str::FromStr;

// CourseInfo matches frontend TypeScript interface
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CourseInfo {
    pub course_id: String,
    pub title: String,
    pub department: String,
    pub level: String,
    pub url: String,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Course {
    pub id: i64,
    pub course_id: String,
    pub title: String,
    pub department: String,
    pub level: String,
    pub url: String,
    pub description: Option<String>,
    pub downloaded: bool,
    pub download_path: Option<String>,
    pub created_at: String,
    pub has_videos: Option<bool>, // NULL = unknown, TRUE = has videos, FALSE = no videos
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct CourseContent {
    pub id: i64,
    pub course_id: i64,
    pub content_type: String, // lecture, pdf, video, assignment, exam
    pub title: String,
    pub url: String,
    pub file_path: Option<String>,
    pub downloaded: bool,
    pub size_bytes: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct SyncMetadata {
    pub id: i64,
    pub last_sync_timestamp: String,
    pub sync_status: String,
    pub total_courses: i64,
    pub error_message: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

pub async fn init_db(db_path: &str) -> Result<SqlitePool> {
    // Create connection options with create_if_missing enabled
    let options = SqliteConnectOptions::from_str(&format!("sqlite://{}", db_path))?
        .create_if_missing(true);

    let pool = SqlitePool::connect_with(options).await?;

    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS courses (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            course_id TEXT UNIQUE NOT NULL,
            title TEXT NOT NULL,
            department TEXT NOT NULL,
            level TEXT NOT NULL,
            url TEXT NOT NULL,
            description TEXT,
            downloaded BOOLEAN DEFAULT 0,
            download_path TEXT,
            created_at TEXT DEFAULT CURRENT_TIMESTAMP,
            updated_at TEXT DEFAULT CURRENT_TIMESTAMP,
            last_synced_at TEXT DEFAULT CURRENT_TIMESTAMP
        )
        "#,
    )
    .execute(&pool)
    .await?;

    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS course_content (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            course_id INTEGER NOT NULL,
            content_type TEXT NOT NULL,
            title TEXT NOT NULL,
            url TEXT NOT NULL,
            file_path TEXT,
            downloaded BOOLEAN DEFAULT 0,
            size_bytes INTEGER,
            FOREIGN KEY (course_id) REFERENCES courses(id)
        )
        "#,
    )
    .execute(&pool)
    .await?;

    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS sync_metadata (
            id INTEGER PRIMARY KEY CHECK (id = 1),
            last_sync_timestamp TEXT NOT NULL,
            sync_status TEXT NOT NULL CHECK (sync_status IN ('success', 'failed', 'in_progress')),
            total_courses INTEGER NOT NULL DEFAULT 0,
            error_message TEXT,
            created_at TEXT DEFAULT CURRENT_TIMESTAMP,
            updated_at TEXT DEFAULT CURRENT_TIMESTAMP
        )
        "#,
    )
    .execute(&pool)
    .await?;

    // Create indexes for performance
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_courses_course_id ON courses(course_id)")
        .execute(&pool)
        .await?;

    sqlx::query("CREATE INDEX IF NOT EXISTS idx_courses_last_synced ON courses(last_synced_at)")
        .execute(&pool)
        .await?;

    sqlx::query("CREATE INDEX IF NOT EXISTS idx_courses_department ON courses(department)")
        .execute(&pool)
        .await?;

    sqlx::query("CREATE INDEX IF NOT EXISTS idx_courses_level ON courses(level)")
        .execute(&pool)
        .await?;

    // Run migrations
    migrate_db_v3(&pool).await?;
    migrate_db_v4(&pool).await?;

    Ok(pool)
}

pub async fn insert_course(pool: &SqlitePool, course: &Course) -> Result<i64> {
    let id = sqlx::query(
        r#"
        INSERT INTO courses (course_id, title, department, level, url, description)
        VALUES (?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&course.course_id)
    .bind(&course.title)
    .bind(&course.department)
    .bind(&course.level)
    .bind(&course.url)
    .bind(&course.description)
    .execute(pool)
    .await?
    .last_insert_rowid();

    Ok(id)
}

pub async fn get_all_courses(pool: &SqlitePool) -> Result<Vec<Course>> {
    let courses = sqlx::query_as::<_, Course>("SELECT * FROM courses")
        .fetch_all(pool)
        .await?;

    Ok(courses)
}

/// Get a course by its URL
pub async fn get_course_by_url(pool: &SqlitePool, url: &str) -> Result<Option<Course>> {
    let course = sqlx::query_as::<_, Course>("SELECT * FROM courses WHERE url = ?")
        .bind(url)
        .fetch_optional(pool)
        .await?;

    Ok(course)
}

/// Mark a course as downloaded (DEPRECATED - use filesystem-based state detection)
///
/// This function is deprecated. The application now uses filesystem-based download state detection.
/// Use `download_state::is_course_downloaded_fs()` to check if a course is downloaded.
///
/// This function now only updates the `download_path` metadata field for backward compatibility.
/// It does NOT update the `downloaded` field.
#[deprecated(
    since = "0.2.0",
    note = "Use filesystem-based state detection via download_state module instead. Function only updates download_path metadata."
)]
pub async fn mark_course_downloaded(
    pool: &SqlitePool,
    course_url: &str,
    download_path: &str,
) -> Result<()> {
    sqlx::query(
        r#"
        UPDATE courses
        SET download_path = ?,
            updated_at = CURRENT_TIMESTAMP
        WHERE url = ?
        "#,
    )
    .bind(download_path)
    .bind(course_url)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn get_course_content(pool: &SqlitePool, course_id: i64) -> Result<Vec<CourseContent>> {
    let content = sqlx::query_as::<_, CourseContent>(
        "SELECT * FROM course_content WHERE course_id = ?"
    )
    .bind(course_id)
    .fetch_all(pool)
    .await?;

    Ok(content)
}

/// Migration function to update existing databases with new schema
pub async fn migrate_db_v2(pool: &SqlitePool) -> Result<()> {
    // Add updated_at column if it doesn't exist
    sqlx::query("ALTER TABLE courses ADD COLUMN updated_at TEXT DEFAULT CURRENT_TIMESTAMP")
        .execute(pool)
        .await
        .ok(); // Ignore error if column already exists

    // Add last_synced_at column if it doesn't exist
    sqlx::query("ALTER TABLE courses ADD COLUMN last_synced_at TEXT DEFAULT CURRENT_TIMESTAMP")
        .execute(pool)
        .await
        .ok(); // Ignore error if column already exists

    // Create sync_metadata table if it doesn't exist
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS sync_metadata (
            id INTEGER PRIMARY KEY CHECK (id = 1),
            last_sync_timestamp TEXT NOT NULL,
            sync_status TEXT NOT NULL CHECK (sync_status IN ('success', 'failed', 'in_progress')),
            total_courses INTEGER NOT NULL DEFAULT 0,
            error_message TEXT,
            created_at TEXT DEFAULT CURRENT_TIMESTAMP,
            updated_at TEXT DEFAULT CURRENT_TIMESTAMP
        )
        "#,
    )
    .execute(pool)
    .await?;

    // Create indexes if they don't exist
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_courses_last_synced ON courses(last_synced_at)")
        .execute(pool)
        .await?;

    Ok(())
}

/// Migration v3: Add download control state persistence
pub async fn migrate_db_v3(pool: &SqlitePool) -> Result<()> {
    // Add download_status column to courses table
    sqlx::query("ALTER TABLE courses ADD COLUMN download_status TEXT DEFAULT 'queued'")
        .execute(pool)
        .await
        .ok(); // Ignore if column exists

    // Create download_state table
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS download_state (
            course_id INTEGER PRIMARY KEY,
            state_json TEXT NOT NULL,
            status TEXT NOT NULL CHECK (status IN ('queued', 'active', 'paused', 'stopped', 'completed', 'failed')),
            created_at TEXT DEFAULT CURRENT_TIMESTAMP,
            updated_at TEXT DEFAULT CURRENT_TIMESTAMP,
            FOREIGN KEY (course_id) REFERENCES courses(id) ON DELETE CASCADE
        )
        "#,
    )
    .execute(pool)
    .await?;

    // Create index for status queries
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_download_state_status ON download_state(status)")
        .execute(pool)
        .await?;

    Ok(())
}

/// Migration v4: Add video availability tracking
///
/// Adds the `has_videos` column to the courses table to track whether each course
/// contains video lectures. This enables filtering courses by video availability.
///
/// Column semantics:
/// - NULL: Video status unknown (not yet detected)
/// - TRUE: Course has at least one video lecture
/// - FALSE: Course has no videos (confirmed)
pub async fn migrate_db_v4(pool: &SqlitePool) -> Result<()> {
    // Add has_videos column to courses table (NULL = unknown, TRUE = has videos, FALSE = no videos)
    sqlx::query("ALTER TABLE courses ADD COLUMN has_videos BOOLEAN NULL")
        .execute(pool)
        .await
        .ok(); // Ignore if column already exists

    // Create index for filtering performance
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_courses_has_videos ON courses(has_videos)")
        .execute(pool)
        .await?;

    Ok(())
}

/// Upsert courses - insert new courses or update existing ones
pub async fn upsert_courses(
    pool: &SqlitePool,
    courses: &[CourseInfo],
) -> Result<usize> {
    let now = chrono::Utc::now().to_rfc3339();
    let mut count = 0;

    for course in courses {
        sqlx::query(
            r#"
            INSERT INTO courses (course_id, title, department, level, url, description, last_synced_at, updated_at)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(course_id) DO UPDATE SET
                title = excluded.title,
                department = excluded.department,
                level = excluded.level,
                url = excluded.url,
                description = excluded.description,
                last_synced_at = excluded.last_synced_at,
                updated_at = excluded.updated_at
            "#,
        )
        .bind(&course.course_id)
        .bind(&course.title)
        .bind(&course.department)
        .bind(&course.level)
        .bind(&course.url)
        .bind(&course.description)
        .bind(&now)
        .bind(&now)
        .execute(pool)
        .await?;

        count += 1;
    }

    Ok(count)
}

/// Get sync metadata
pub async fn get_sync_metadata(pool: &SqlitePool) -> Result<Option<SyncMetadata>> {
    let metadata = sqlx::query_as::<_, SyncMetadata>(
        "SELECT * FROM sync_metadata WHERE id = 1"
    )
    .fetch_optional(pool)
    .await?;

    Ok(metadata)
}

/// Update sync metadata
pub async fn update_sync_metadata(
    pool: &SqlitePool,
    status: &str,
    total_courses: i64,
    error_message: Option<&str>,
) -> Result<()> {
    let now = chrono::Utc::now().to_rfc3339();

    sqlx::query(
        r#"
        INSERT INTO sync_metadata (id, last_sync_timestamp, sync_status, total_courses, error_message, updated_at)
        VALUES (1, ?, ?, ?, ?, ?)
        ON CONFLICT(id) DO UPDATE SET
            last_sync_timestamp = excluded.last_sync_timestamp,
            sync_status = excluded.sync_status,
            total_courses = excluded.total_courses,
            error_message = excluded.error_message,
            updated_at = excluded.updated_at
        "#,
    )
    .bind(&now)
    .bind(status)
    .bind(total_courses)
    .bind(error_message)
    .bind(&now)
    .execute(pool)
    .await?;

    Ok(())
}

// VIDEO DATABASE FUNCTIONS

/// Insert video metadata into course_content table
pub async fn insert_videos(
    pool: &SqlitePool,
    course_id: i64,
    videos: &[crate::video_scraper::VideoInfo],
) -> Result<()> {
    for video in videos {
        sqlx::query(
            r#"
            INSERT INTO course_content (
                course_id, content_type, title, url, downloaded, file_path, size_bytes
            )
            VALUES (?, 'video', ?, ?, false, NULL, NULL)
            "#,
        )
        .bind(course_id)
        .bind(&video.title)
        .bind(&video.youtube_url)
        .execute(pool)
        .await?;
    }
    Ok(())
}

/// Update video download status (DEPRECATED - use filesystem-based state detection)
///
/// This function is deprecated. The application now uses filesystem-based download state detection.
/// Use `download_state::is_video_downloaded_fs()` to check if a video is downloaded.
///
/// This function now only updates the `file_path` and `size_bytes` metadata fields.
/// It does NOT update the `downloaded` field.
#[deprecated(
    since = "0.2.0",
    note = "Use filesystem-based state detection via download_state module instead. Function only updates file_path and size_bytes metadata."
)]
pub async fn update_video_download_status(
    pool: &SqlitePool,
    course_id: i64,
    youtube_id: &str,
    file_path: &std::path::Path,
    file_size: u64,
) -> Result<()> {
    let youtube_url = format!("https://www.youtube.com/watch?v={}", youtube_id);

    sqlx::query(
        r#"
        UPDATE course_content
        SET file_path = ?,
            size_bytes = ?
        WHERE course_id = ? AND url = ? AND content_type = 'video'
        "#,
    )
    .bind(file_path.to_str().unwrap())
    .bind(file_size as i64)
    .bind(course_id)
    .bind(&youtube_url)
    .execute(pool)
    .await?;

    Ok(())
}

/// Get all videos for a course
pub async fn get_course_videos(
    pool: &SqlitePool,
    course_id: i64,
) -> Result<Vec<CourseContent>> {
    let videos = sqlx::query_as::<_, CourseContent>(
        "SELECT * FROM course_content WHERE course_id = ? AND content_type = 'video'"
    )
    .bind(course_id)
    .fetch_all(pool)
    .await?;

    Ok(videos)
}

/// Mark video as failed (logs error but doesn't update database)
/// Note: The course_content table doesn't have an error column,
/// so we just log the error. Could be extended later.
pub async fn mark_video_failed(
    _pool: &SqlitePool,
    course_id: i64,
    youtube_id: &str,
    error: &str,
) -> Result<()> {
    eprintln!(
        "Video download failed - course_id: {}, youtube_id: {}, error: {}",
        course_id, youtube_id, error
    );

    // Optionally, we could set downloaded=false explicitly, but it's already false by default
    // For now, just log the error

    Ok(())
}

// VIDEO COURSES FILTER FUNCTIONS

/// Update has_videos field for a course
///
/// Sets the video availability status for a specific course. This is typically called
/// after video detection to cache whether the course contains videos.
///
/// # Arguments
/// * `pool` - Database connection pool
/// * `course_id` - The database ID of the course
/// * `has_videos` - True if course has videos, false otherwise
///
/// # Example
/// ```ignore
/// update_course_has_videos(&pool, 42, true).await?;
/// ```
pub async fn update_course_has_videos(
    pool: &SqlitePool,
    course_id: i64,
    has_videos: bool,
) -> Result<()> {
    sqlx::query(
        r#"
        UPDATE courses
        SET has_videos = ?,
            updated_at = CURRENT_TIMESTAMP
        WHERE id = ?
        "#,
    )
    .bind(has_videos)
    .bind(course_id)
    .execute(pool)
    .await?;

    Ok(())
}

// DOWNLOAD STATE FUNCTIONS

/// Insert or update download state
pub async fn upsert_download_state(
    pool: &SqlitePool,
    course_id: i64,
    state_json: &str,
    status: &str,
) -> Result<()> {
    let now = chrono::Utc::now().to_rfc3339();

    sqlx::query(
        r#"
        INSERT INTO download_state (course_id, state_json, status, updated_at)
        VALUES (?, ?, ?, ?)
        ON CONFLICT(course_id) DO UPDATE SET
            state_json = excluded.state_json,
            status = excluded.status,
            updated_at = excluded.updated_at
        "#,
    )
    .bind(course_id)
    .bind(state_json)
    .bind(status)
    .bind(&now)
    .execute(pool)
    .await?;

    Ok(())
}

/// Get download state for a course
pub async fn get_download_state(
    pool: &SqlitePool,
    course_id: i64,
) -> Result<Option<(String, String)>> {
    let result = sqlx::query_as::<_, (String, String)>(
        "SELECT state_json, status FROM download_state WHERE course_id = ?"
    )
    .bind(course_id)
    .fetch_optional(pool)
    .await?;

    Ok(result)
}

/// Delete download state
pub async fn delete_download_state(
    pool: &SqlitePool,
    course_id: i64,
) -> Result<()> {
    sqlx::query("DELETE FROM download_state WHERE course_id = ?")
        .bind(course_id)
        .execute(pool)
        .await?;

    Ok(())
}

/// Update course download status
pub async fn update_course_download_status(
    pool: &SqlitePool,
    course_id: i64,
    status: &str,
) -> Result<()> {
    sqlx::query(
        "UPDATE courses SET download_status = ? WHERE id = ?"
    )
    .bind(status)
    .bind(course_id)
    .execute(pool)
    .await?;

    Ok(())
}

/// Get all courses with paused downloads
pub async fn get_paused_downloads(pool: &SqlitePool) -> Result<Vec<Course>> {
    let courses = sqlx::query_as::<_, Course>(
        "SELECT * FROM courses WHERE download_status = 'paused'"
    )
    .fetch_all(pool)
    .await?;

    Ok(courses)
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn setup_test_db() -> SqlitePool {
        let pool = SqlitePool::connect("sqlite::memory:").await.unwrap();

        // Create tables directly in memory
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS courses (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                course_id TEXT UNIQUE NOT NULL,
                title TEXT NOT NULL,
                department TEXT NOT NULL,
                level TEXT NOT NULL,
                url TEXT NOT NULL,
                description TEXT,
                downloaded BOOLEAN DEFAULT 0,
                download_path TEXT,
                created_at TEXT DEFAULT CURRENT_TIMESTAMP,
                updated_at TEXT DEFAULT CURRENT_TIMESTAMP,
                last_synced_at TEXT DEFAULT CURRENT_TIMESTAMP
            )
            "#,
        )
        .execute(&pool)
        .await
        .unwrap();

        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS course_content (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                course_id INTEGER NOT NULL,
                content_type TEXT NOT NULL,
                title TEXT NOT NULL,
                url TEXT NOT NULL,
                file_path TEXT,
                downloaded BOOLEAN DEFAULT 0,
                size_bytes INTEGER,
                FOREIGN KEY (course_id) REFERENCES courses(id)
            )
            "#,
        )
        .execute(&pool)
        .await
        .unwrap();

        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS sync_metadata (
                id INTEGER PRIMARY KEY CHECK (id = 1),
                last_sync_timestamp TEXT NOT NULL,
                sync_status TEXT NOT NULL CHECK (sync_status IN ('success', 'failed', 'in_progress')),
                total_courses INTEGER NOT NULL DEFAULT 0,
                error_message TEXT,
                created_at TEXT DEFAULT CURRENT_TIMESTAMP,
                updated_at TEXT DEFAULT CURRENT_TIMESTAMP
            )
            "#,
        )
        .execute(&pool)
        .await
        .unwrap();

        pool
    }

    #[tokio::test]
    async fn test_upsert_courses_no_duplicates() {
        let pool = setup_test_db().await;

        let courses = vec![
            CourseInfo {
                course_id: "6.001".to_string(),
                title: "Intro to CS".to_string(),
                department: "EECS".to_string(),
                level: "Undergraduate".to_string(),
                url: "https://ocw.mit.edu/courses/6-001".to_string(),
                description: Some("Introduction to Computer Science".to_string()),
            }
        ];

        // Insert once
        let count1 = upsert_courses(&pool, &courses).await.unwrap();
        assert_eq!(count1, 1);

        // Insert same course again
        let count2 = upsert_courses(&pool, &courses).await.unwrap();
        assert_eq!(count2, 1);

        // Verify only 1 course in DB
        let all = get_all_courses(&pool).await.unwrap();
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].course_id, "6.001");
        assert_eq!(all[0].title, "Intro to CS");
    }

    #[tokio::test]
    async fn test_sync_metadata_single_row() {
        let pool = setup_test_db().await;

        // First update
        update_sync_metadata(&pool, "success", 100, None).await.unwrap();
        let meta1 = get_sync_metadata(&pool).await.unwrap().unwrap();
        assert_eq!(meta1.total_courses, 100);
        assert_eq!(meta1.sync_status, "success");

        // Second update - should replace, not insert
        update_sync_metadata(&pool, "success", 200, None).await.unwrap();
        let meta2 = get_sync_metadata(&pool).await.unwrap().unwrap();
        assert_eq!(meta2.total_courses, 200);

        // Should still be single row
        let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM sync_metadata")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(count.0, 1);
    }

    #[tokio::test]
    async fn test_upsert_updates_existing_course() {
        let pool = setup_test_db().await;

        let courses_v1 = vec![
            CourseInfo {
                course_id: "6.001".to_string(),
                title: "Intro to CS - Old Title".to_string(),
                department: "EECS".to_string(),
                level: "Undergraduate".to_string(),
                url: "https://ocw.mit.edu/courses/6-001".to_string(),
                description: Some("Old description".to_string()),
            }
        ];

        // Insert first version
        upsert_courses(&pool, &courses_v1).await.unwrap();

        // Update with new data
        let courses_v2 = vec![
            CourseInfo {
                course_id: "6.001".to_string(),
                title: "Intro to CS - New Title".to_string(),
                department: "EECS".to_string(),
                level: "Undergraduate".to_string(),
                url: "https://ocw.mit.edu/courses/6-001-updated".to_string(),
                description: Some("New description".to_string()),
            }
        ];

        upsert_courses(&pool, &courses_v2).await.unwrap();

        // Verify updated
        let all = get_all_courses(&pool).await.unwrap();
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].title, "Intro to CS - New Title");
        assert_eq!(all[0].url, "https://ocw.mit.edu/courses/6-001-updated");
        assert_eq!(all[0].description, Some("New description".to_string()));
    }

    // VIDEO DATABASE TESTS

    #[tokio::test]
    async fn test_insert_and_get_videos() {
        let pool = setup_test_db().await;

        // First insert a course
        let courses = vec![
            CourseInfo {
                course_id: "6.001".to_string(),
                title: "Intro to CS".to_string(),
                department: "EECS".to_string(),
                level: "Undergraduate".to_string(),
                url: "https://ocw.mit.edu/courses/6-001".to_string(),
                description: None,
            }
        ];
        upsert_courses(&pool, &courses).await.unwrap();

        // Get the course ID
        let all_courses = get_all_courses(&pool).await.unwrap();
        let course_id = all_courses[0].id;

        // Insert videos
        let videos = vec![
            crate::video_scraper::VideoInfo {
                youtube_id: "dQw4w9WgXcQ".to_string(),
                title: "Lecture 1: Introduction".to_string(),
                youtube_url: "https://www.youtube.com/watch?v=dQw4w9WgXcQ".to_string(),
                lecture_number: Some(1),
            },
            crate::video_scraper::VideoInfo {
                youtube_id: "abc123XYZ_-".to_string(),
                title: "Lecture 2: Data Structures".to_string(),
                youtube_url: "https://www.youtube.com/watch?v=abc123XYZ_-".to_string(),
                lecture_number: Some(2),
            }
        ];

        insert_videos(&pool, course_id, &videos).await.unwrap();

        // Retrieve videos
        let retrieved = get_course_videos(&pool, course_id).await.unwrap();
        assert_eq!(retrieved.len(), 2);
        assert_eq!(retrieved[0].content_type, "video");
        assert_eq!(retrieved[0].title, "Lecture 1: Introduction");
        assert_eq!(retrieved[0].url, "https://www.youtube.com/watch?v=dQw4w9WgXcQ");
        assert_eq!(retrieved[0].downloaded, false);
        assert_eq!(retrieved[0].file_path, None);
        assert_eq!(retrieved[0].size_bytes, None);

        assert_eq!(retrieved[1].content_type, "video");
        assert_eq!(retrieved[1].title, "Lecture 2: Data Structures");
    }

    #[tokio::test]
    async fn test_insert_videos_empty() {
        let pool = setup_test_db().await;

        // Insert course
        let courses = vec![
            CourseInfo {
                course_id: "6.001".to_string(),
                title: "Intro to CS".to_string(),
                department: "EECS".to_string(),
                level: "Undergraduate".to_string(),
                url: "https://ocw.mit.edu/courses/6-001".to_string(),
                description: None,
            }
        ];
        upsert_courses(&pool, &courses).await.unwrap();
        let course_id = get_all_courses(&pool).await.unwrap()[0].id;

        // Insert empty vector
        let videos: Vec<crate::video_scraper::VideoInfo> = vec![];
        insert_videos(&pool, course_id, &videos).await.unwrap();

        // Should have no videos
        let retrieved = get_course_videos(&pool, course_id).await.unwrap();
        assert_eq!(retrieved.len(), 0);
    }

    #[tokio::test]
    async fn test_update_video_download_status() {
        let pool = setup_test_db().await;

        // Insert course and video
        let courses = vec![
            CourseInfo {
                course_id: "6.001".to_string(),
                title: "Intro to CS".to_string(),
                department: "EECS".to_string(),
                level: "Undergraduate".to_string(),
                url: "https://ocw.mit.edu/courses/6-001".to_string(),
                description: None,
            }
        ];
        upsert_courses(&pool, &courses).await.unwrap();
        let course_id = get_all_courses(&pool).await.unwrap()[0].id;

        let videos = vec![
            crate::video_scraper::VideoInfo {
                youtube_id: "dQw4w9WgXcQ".to_string(),
                title: "Lecture 1".to_string(),
                youtube_url: "https://www.youtube.com/watch?v=dQw4w9WgXcQ".to_string(),
                lecture_number: Some(1),
            }
        ];
        insert_videos(&pool, course_id, &videos).await.unwrap();

        // Update download status (deprecated function - only updates metadata now)
        let file_path = std::path::Path::new("/videos/lecture-1.mp4");
        let file_size = 1024 * 1024 * 50; // 50 MB

        #[allow(deprecated)]
        update_video_download_status(
            &pool,
            course_id,
            "dQw4w9WgXcQ",
            file_path,
            file_size
        ).await.unwrap();

        // Verify metadata update (file_path and size_bytes)
        // Note: downloaded field is NOT updated by deprecated function (remains false)
        let retrieved = get_course_videos(&pool, course_id).await.unwrap();
        assert_eq!(retrieved.len(), 1);
        assert_eq!(retrieved[0].file_path, Some("/videos/lecture-1.mp4".to_string()));
        assert_eq!(retrieved[0].size_bytes, Some(file_size as i64));
        // downloaded field should still be false since deprecated function doesn't update it
        assert_eq!(retrieved[0].downloaded, false);
    }

    #[tokio::test]
    async fn test_get_course_videos_filters_by_type() {
        let pool = setup_test_db().await;

        // Insert course
        let courses = vec![
            CourseInfo {
                course_id: "6.001".to_string(),
                title: "Intro to CS".to_string(),
                department: "EECS".to_string(),
                level: "Undergraduate".to_string(),
                url: "https://ocw.mit.edu/courses/6-001".to_string(),
                description: None,
            }
        ];
        upsert_courses(&pool, &courses).await.unwrap();
        let course_id = get_all_courses(&pool).await.unwrap()[0].id;

        // Insert video
        let videos = vec![
            crate::video_scraper::VideoInfo {
                youtube_id: "dQw4w9WgXcQ".to_string(),
                title: "Lecture 1".to_string(),
                youtube_url: "https://www.youtube.com/watch?v=dQw4w9WgXcQ".to_string(),
                lecture_number: Some(1),
            }
        ];
        insert_videos(&pool, course_id, &videos).await.unwrap();

        // Insert non-video content manually
        sqlx::query(
            r#"
            INSERT INTO course_content (course_id, content_type, title, url, downloaded, file_path, size_bytes)
            VALUES (?, 'pdf', 'Lecture Notes', 'https://example.com/notes.pdf', false, NULL, NULL)
            "#,
        )
        .bind(course_id)
        .execute(&pool)
        .await
        .unwrap();

        // get_course_videos should only return videos
        let videos_only = get_course_videos(&pool, course_id).await.unwrap();
        assert_eq!(videos_only.len(), 1);
        assert_eq!(videos_only[0].content_type, "video");

        // get_course_content should return all content
        let all_content = get_course_content(&pool, course_id).await.unwrap();
        assert_eq!(all_content.len(), 2);
    }

    #[tokio::test]
    async fn test_mark_video_failed() {
        let pool = setup_test_db().await;

        // This function just logs errors, so we're just testing it doesn't panic
        let result = mark_video_failed(
            &pool,
            1,
            "dQw4w9WgXcQ",
            "Network timeout"
        ).await;

        assert!(result.is_ok());
    }

    // DOWNLOAD STATE TESTS

    async fn setup_test_db_with_download_state() -> SqlitePool {
        let pool = setup_test_db().await;

        // Add download_state table
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS download_state (
                course_id INTEGER PRIMARY KEY,
                state_json TEXT NOT NULL,
                status TEXT NOT NULL CHECK (status IN ('queued', 'active', 'paused', 'stopped', 'completed', 'failed')),
                created_at TEXT DEFAULT CURRENT_TIMESTAMP,
                updated_at TEXT DEFAULT CURRENT_TIMESTAMP
            )
            "#,
        )
        .execute(&pool)
        .await
        .unwrap();

        // Insert a test course
        let courses = vec![CourseInfo {
            course_id: "test-course".to_string(),
            title: "Test Course".to_string(),
            department: "Test Dept".to_string(),
            level: "Undergraduate".to_string(),
            url: "https://example.com/test".to_string(),
            description: None,
        }];
        upsert_courses(&pool, &courses).await.unwrap();

        pool
    }

    #[tokio::test]
    async fn test_upsert_download_state() {
        let pool = setup_test_db_with_download_state().await;
        let state_json = r#"{"course_id":1,"status":"paused"}"#;

        // Insert state
        upsert_download_state(&pool, 1, state_json, "paused").await.unwrap();

        // Retrieve state
        let result = get_download_state(&pool, 1).await.unwrap().unwrap();
        assert_eq!(result.0, state_json);
        assert_eq!(result.1, "paused");

        // Update state
        let state_json2 = r#"{"course_id":1,"status":"active"}"#;
        upsert_download_state(&pool, 1, state_json2, "active").await.unwrap();

        // Verify updated
        let result = get_download_state(&pool, 1).await.unwrap().unwrap();
        assert_eq!(result.0, state_json2);
        assert_eq!(result.1, "active");

        // Verify still only one row
        let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM download_state")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(count.0, 1);
    }

    #[tokio::test]
    async fn test_get_download_state_not_found() {
        let pool = setup_test_db_with_download_state().await;

        // Query non-existent state
        let result = get_download_state(&pool, 999).await.unwrap();
        assert!(result.is_none());
    }

    #[tokio::test]
    async fn test_delete_download_state() {
        let pool = setup_test_db_with_download_state().await;
        let state_json = r#"{"course_id":1,"status":"completed"}"#;

        // Insert state
        upsert_download_state(&pool, 1, state_json, "completed").await.unwrap();

        // Verify it exists
        let result = get_download_state(&pool, 1).await.unwrap();
        assert!(result.is_some());

        // Delete state
        delete_download_state(&pool, 1).await.unwrap();

        // Verify it's gone
        let result = get_download_state(&pool, 1).await.unwrap();
        assert!(result.is_none());
    }

    #[tokio::test]
    async fn test_update_course_download_status() {
        let pool = setup_test_db_with_download_state().await;

        // Add download_status column to courses
        sqlx::query("ALTER TABLE courses ADD COLUMN download_status TEXT DEFAULT 'queued'")
            .execute(&pool)
            .await
            .ok();

        // Get course ID
        let all_courses = get_all_courses(&pool).await.unwrap();
        let course_id = all_courses[0].id;

        // Update download status
        update_course_download_status(&pool, course_id, "active").await.unwrap();

        // Verify update (note: we'd need to add download_status to Course struct to check)
        // For now just ensure no error
    }

    #[tokio::test]
    async fn test_get_paused_downloads() {
        let pool = setup_test_db_with_download_state().await;

        // Add download_status column to courses if not exists
        sqlx::query("ALTER TABLE courses ADD COLUMN download_status TEXT DEFAULT 'queued'")
            .execute(&pool)
            .await
            .ok();

        // Insert some courses
        let courses = vec![
            CourseInfo {
                course_id: "course1".to_string(),
                title: "Course 1".to_string(),
                department: "Dept".to_string(),
                level: "Undergraduate".to_string(),
                url: "https://example.com/1".to_string(),
                description: None,
            },
            CourseInfo {
                course_id: "course2".to_string(),
                title: "Course 2".to_string(),
                department: "Dept".to_string(),
                level: "Graduate".to_string(),
                url: "https://example.com/2".to_string(),
                description: None,
            },
        ];
        upsert_courses(&pool, &courses).await.unwrap();

        // Get course IDs
        let all_courses = get_all_courses(&pool).await.unwrap();

        // Set one to paused
        update_course_download_status(&pool, all_courses[0].id, "paused").await.unwrap();

        // Get paused downloads
        let paused = get_paused_downloads(&pool).await.unwrap();
        assert_eq!(paused.len(), 1);
        assert_eq!(paused[0].course_id, "test-course"); // From setup
    }

    // HAS_VIDEOS TESTS

    #[tokio::test]
    async fn test_update_course_has_videos() {
        let pool = setup_test_db().await;

        // Run migration v4 to add has_videos column
        migrate_db_v4(&pool).await.unwrap();

        // Insert a course
        let courses = vec![CourseInfo {
            course_id: "6.006".to_string(),
            title: "Introduction to Algorithms".to_string(),
            department: "Electrical Engineering and Computer Science".to_string(),
            level: "Undergraduate".to_string(),
            url: "https://ocw.mit.edu/courses/6-006-introduction-to-algorithms-fall-2011/".to_string(),
            description: Some("This course provides an introduction to algorithms.".to_string()),
        }];
        upsert_courses(&pool, &courses).await.unwrap();

        // Get the course to get its ID
        let all_courses = get_all_courses(&pool).await.unwrap();
        assert_eq!(all_courses.len(), 1);
        let course_id = all_courses[0].id;

        // Initially, has_videos should be None (NULL)
        assert_eq!(all_courses[0].has_videos, None);

        // Update has_videos to true
        update_course_has_videos(&pool, course_id, true).await.unwrap();

        // Verify update
        let updated_courses = get_all_courses(&pool).await.unwrap();
        assert_eq!(updated_courses[0].has_videos, Some(true));

        // Update has_videos to false
        update_course_has_videos(&pool, course_id, false).await.unwrap();

        // Verify update
        let updated_courses = get_all_courses(&pool).await.unwrap();
        assert_eq!(updated_courses[0].has_videos, Some(false));
    }

    #[tokio::test]
    async fn test_migrate_db_v4_idempotency() {
        let pool = setup_test_db().await;

        // Run migration v4 first time
        let result1 = migrate_db_v4(&pool).await;
        assert!(result1.is_ok());

        // Run migration v4 second time (should not error)
        let result2 = migrate_db_v4(&pool).await;
        assert!(result2.is_ok());

        // Verify column exists by inserting a course and updating has_videos
        let courses = vec![CourseInfo {
            course_id: "test".to_string(),
            title: "Test Course".to_string(),
            department: "Test".to_string(),
            level: "Undergraduate".to_string(),
            url: "https://example.com".to_string(),
            description: None,
        }];
        upsert_courses(&pool, &courses).await.unwrap();

        let all_courses = get_all_courses(&pool).await.unwrap();
        let course_id = all_courses[0].id;

        // Should be able to update has_videos
        let update_result = update_course_has_videos(&pool, course_id, true).await;
        assert!(update_result.is_ok());

        // Verify the value
        let updated_courses = get_all_courses(&pool).await.unwrap();
        assert_eq!(updated_courses[0].has_videos, Some(true));
    }
}
