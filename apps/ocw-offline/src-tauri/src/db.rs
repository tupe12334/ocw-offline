use anyhow::Result;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, SqlitePool};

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
    let pool = SqlitePool::connect(&format!("sqlite://{}", db_path)).await?;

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

/// Upsert courses - insert new courses or update existing ones
pub async fn upsert_courses(
    pool: &SqlitePool,
    courses: &[crate::scraper::CourseInfo],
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
