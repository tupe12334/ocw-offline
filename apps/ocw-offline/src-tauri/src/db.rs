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
            created_at TEXT DEFAULT CURRENT_TIMESTAMP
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
