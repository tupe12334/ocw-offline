use anyhow::Result;
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use std::path::PathBuf;

/// Serializable download state
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadState {
    pub course_id: i64,
    pub course_slug: String,
    pub status: DownloadStatus,

    // Progress tracking
    pub total_files: usize,
    pub completed_files: usize,
    pub completed_file_paths: Vec<String>,

    // Current file being downloaded
    pub current_file_url: Option<String>,
    pub current_file_path: Option<String>,
    pub current_file_bytes_downloaded: u64,

    // Video download state
    pub include_videos: bool,
    pub total_videos: usize,
    pub completed_videos: usize,
    pub completed_video_ids: Vec<String>,

    // Metadata
    pub paused_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum DownloadStatus {
    Queued,
    Active,
    Paused,
    Stopped,
    Completed,
    Failed,
}

impl ToString for DownloadStatus {
    fn to_string(&self) -> String {
        match self {
            DownloadStatus::Queued => "queued".to_string(),
            DownloadStatus::Active => "active".to_string(),
            DownloadStatus::Paused => "paused".to_string(),
            DownloadStatus::Stopped => "stopped".to_string(),
            DownloadStatus::Completed => "completed".to_string(),
            DownloadStatus::Failed => "failed".to_string(),
        }
    }
}

/// Save download state to database
pub async fn save_download_state(
    pool: &SqlitePool,
    course_id: i64,
    state: &DownloadState,
) -> Result<()> {
    let state_json = serde_json::to_string(state)?;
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
    .bind(&state_json)
    .bind(&state.status.to_string())
    .bind(&now)
    .execute(pool)
    .await?;

    Ok(())
}

/// Restore download state from database
pub async fn restore_download_state(
    pool: &SqlitePool,
    course_id: i64,
) -> Result<Option<DownloadState>> {
    let result = sqlx::query_as::<_, (String, String)>(
        "SELECT state_json, status FROM download_state WHERE course_id = ?"
    )
    .bind(course_id)
    .fetch_optional(pool)
    .await?;

    if let Some((state_json, _status)) = result {
        let state: DownloadState = serde_json::from_str(&state_json)?;
        Ok(Some(state))
    } else {
        Ok(None)
    }
}

/// Delete download state (called after completion or stop)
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

/// Verify that partial files exist and match expected size
pub async fn verify_partial_files(state: &DownloadState) -> Result<()> {
    for file_path in &state.completed_file_paths {
        let path = PathBuf::from(file_path);

        // Check file exists
        if !path.exists() {
            return Err(anyhow::anyhow!("File missing: {}", file_path));
        }

        // Check file size is reasonable (> 0 bytes)
        let metadata = tokio::fs::metadata(&path).await?;
        if metadata.len() == 0 {
            return Err(anyhow::anyhow!("File corrupted (0 bytes): {}", file_path));
        }
    }

    Ok(())
}

/// Clean up partial files (called when user chooses delete on stop)
pub async fn cleanup_partial_files(state: &DownloadState) -> Result<()> {
    for file_path in &state.completed_file_paths {
        let path = PathBuf::from(file_path);

        if path.exists() {
            tokio::fs::remove_file(&path).await.ok();
        }
    }

    // Also clean up current file if exists
    if let Some(current_path) = &state.current_file_path {
        let path = PathBuf::from(current_path);
        if path.exists() {
            tokio::fs::remove_file(&path).await.ok();
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_download_status_serialization() {
        let status = DownloadStatus::Paused;
        let json = serde_json::to_string(&status).unwrap();
        assert_eq!(json, "\"paused\"");

        let deserialized: DownloadStatus = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized, DownloadStatus::Paused);
    }

    #[test]
    fn test_download_status_to_string() {
        assert_eq!(DownloadStatus::Queued.to_string(), "queued");
        assert_eq!(DownloadStatus::Active.to_string(), "active");
        assert_eq!(DownloadStatus::Paused.to_string(), "paused");
        assert_eq!(DownloadStatus::Stopped.to_string(), "stopped");
        assert_eq!(DownloadStatus::Completed.to_string(), "completed");
        assert_eq!(DownloadStatus::Failed.to_string(), "failed");
    }

    #[tokio::test]
    async fn test_verify_partial_files_missing() {
        let state = DownloadState {
            course_id: 1,
            course_slug: "test".to_string(),
            status: DownloadStatus::Paused,
            total_files: 1,
            completed_files: 1,
            completed_file_paths: vec!["/nonexistent/file.pdf".to_string()],
            current_file_url: None,
            current_file_path: None,
            current_file_bytes_downloaded: 0,
            include_videos: false,
            total_videos: 0,
            completed_videos: 0,
            completed_video_ids: vec![],
            paused_at: None,
            created_at: chrono::Utc::now().to_rfc3339(),
            updated_at: chrono::Utc::now().to_rfc3339(),
        };

        let result = verify_partial_files(&state).await;
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("File missing"));
    }

    #[tokio::test]
    async fn test_save_and_restore_state() {
        // Create in-memory database
        let pool = SqlitePool::connect("sqlite::memory:").await.unwrap();

        // Create download_state table
        sqlx::query(
            r#"
            CREATE TABLE download_state (
                course_id INTEGER PRIMARY KEY,
                state_json TEXT NOT NULL,
                status TEXT NOT NULL,
                created_at TEXT DEFAULT CURRENT_TIMESTAMP,
                updated_at TEXT DEFAULT CURRENT_TIMESTAMP
            )
            "#,
        )
        .execute(&pool)
        .await
        .unwrap();

        // Create test state
        let state = DownloadState {
            course_id: 42,
            course_slug: "test-course".to_string(),
            status: DownloadStatus::Paused,
            total_files: 10,
            completed_files: 5,
            completed_file_paths: vec!["file1.pdf".to_string(), "file2.pdf".to_string()],
            current_file_url: Some("http://example.com/file3.pdf".to_string()),
            current_file_path: Some("/tmp/file3.pdf".to_string()),
            current_file_bytes_downloaded: 1024,
            include_videos: true,
            total_videos: 3,
            completed_videos: 1,
            completed_video_ids: vec!["video1".to_string()],
            paused_at: Some(chrono::Utc::now().to_rfc3339()),
            created_at: chrono::Utc::now().to_rfc3339(),
            updated_at: chrono::Utc::now().to_rfc3339(),
        };

        // Save state
        save_download_state(&pool, 42, &state).await.unwrap();

        // Restore state
        let restored = restore_download_state(&pool, 42).await.unwrap().unwrap();

        // Verify fields match
        assert_eq!(restored.course_id, 42);
        assert_eq!(restored.course_slug, "test-course");
        assert_eq!(restored.status, DownloadStatus::Paused);
        assert_eq!(restored.total_files, 10);
        assert_eq!(restored.completed_files, 5);
        assert_eq!(restored.completed_file_paths.len(), 2);
        assert_eq!(restored.current_file_bytes_downloaded, 1024);
        assert_eq!(restored.total_videos, 3);
        assert_eq!(restored.completed_videos, 1);
        assert!(restored.paused_at.is_some());
    }

    #[tokio::test]
    async fn test_delete_download_state() {
        // Create in-memory database
        let pool = SqlitePool::connect("sqlite::memory:").await.unwrap();

        // Create table
        sqlx::query(
            r#"
            CREATE TABLE download_state (
                course_id INTEGER PRIMARY KEY,
                state_json TEXT NOT NULL,
                status TEXT NOT NULL,
                created_at TEXT DEFAULT CURRENT_TIMESTAMP,
                updated_at TEXT DEFAULT CURRENT_TIMESTAMP
            )
            "#,
        )
        .execute(&pool)
        .await
        .unwrap();

        // Create and save state
        let state = DownloadState {
            course_id: 100,
            course_slug: "test".to_string(),
            status: DownloadStatus::Completed,
            total_files: 5,
            completed_files: 5,
            completed_file_paths: vec![],
            current_file_url: None,
            current_file_path: None,
            current_file_bytes_downloaded: 0,
            include_videos: false,
            total_videos: 0,
            completed_videos: 0,
            completed_video_ids: vec![],
            paused_at: None,
            created_at: chrono::Utc::now().to_rfc3339(),
            updated_at: chrono::Utc::now().to_rfc3339(),
        };

        save_download_state(&pool, 100, &state).await.unwrap();

        // Verify state exists
        let restored = restore_download_state(&pool, 100).await.unwrap();
        assert!(restored.is_some());

        // Delete state
        delete_download_state(&pool, 100).await.unwrap();

        // Verify state is gone
        let restored = restore_download_state(&pool, 100).await.unwrap();
        assert!(restored.is_none());
    }

    #[tokio::test]
    async fn test_verify_partial_files_with_empty_file() {
        // Create a temp file with 0 bytes
        let temp_dir = std::env::temp_dir();
        let temp_file = temp_dir.join("test_empty_file.txt");
        tokio::fs::write(&temp_file, b"").await.unwrap();

        let state = DownloadState {
            course_id: 1,
            course_slug: "test".to_string(),
            status: DownloadStatus::Paused,
            total_files: 1,
            completed_files: 1,
            completed_file_paths: vec![temp_file.to_str().unwrap().to_string()],
            current_file_url: None,
            current_file_path: None,
            current_file_bytes_downloaded: 0,
            include_videos: false,
            total_videos: 0,
            completed_videos: 0,
            completed_video_ids: vec![],
            paused_at: None,
            created_at: chrono::Utc::now().to_rfc3339(),
            updated_at: chrono::Utc::now().to_rfc3339(),
        };

        let result = verify_partial_files(&state).await;
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("corrupted"));

        // Cleanup
        tokio::fs::remove_file(&temp_file).await.ok();
    }

    #[tokio::test]
    async fn test_cleanup_partial_files() {
        // Create temp files
        let temp_dir = std::env::temp_dir();
        let file1 = temp_dir.join("test_cleanup_1.txt");
        let file2 = temp_dir.join("test_cleanup_2.txt");

        tokio::fs::write(&file1, b"test data 1").await.unwrap();
        tokio::fs::write(&file2, b"test data 2").await.unwrap();

        let state = DownloadState {
            course_id: 1,
            course_slug: "test".to_string(),
            status: DownloadStatus::Stopped,
            total_files: 2,
            completed_files: 1,
            completed_file_paths: vec![
                file1.to_str().unwrap().to_string(),
            ],
            current_file_url: None,
            current_file_path: Some(file2.to_str().unwrap().to_string()),
            current_file_bytes_downloaded: 100,
            include_videos: false,
            total_videos: 0,
            completed_videos: 0,
            completed_video_ids: vec![],
            paused_at: None,
            created_at: chrono::Utc::now().to_rfc3339(),
            updated_at: chrono::Utc::now().to_rfc3339(),
        };

        // Verify files exist
        assert!(file1.exists());
        assert!(file2.exists());

        // Cleanup
        cleanup_partial_files(&state).await.unwrap();

        // Verify files are deleted
        assert!(!file1.exists());
        assert!(!file2.exists());
    }
}
