//! Download State Management and Filesystem-Based Detection
//!
//! This module provides two primary functions:
//! 1. **Download Progress Tracking**: Save/restore/manage download state during active downloads
//! 2. **Filesystem-Based State Detection**: Determine if content is downloaded by checking filesystem
//!
//! ## Filesystem-Based Download Detection
//!
//! The application uses filesystem existence as the single source of truth for download state,
//! rather than relying on database boolean flags. This approach provides several benefits:
//!
//! - **Self-Healing**: Automatically detects manual file additions/deletions
//! - **No Desynchronization**: Filesystem and "state" are one and the same
//! - **Simplicity**: Direct file checks are faster and more reliable than database queries
//! - **Backward Compatible**: Database `downloaded` fields remain but are ignored
//!
//! ## Design Philosophy
//!
//! If a file exists on disk (with size > 0), the content is downloaded. If not, it isn't.
//! This removes the need for complex state synchronization and prevents bugs where the
//! database says "downloaded" but the file is missing, or vice versa.
//!
//! ## Usage
//!
//! ```rust,ignore
//! use std::path::Path;
//! use crate::download_state::{is_course_downloaded_fs, is_video_downloaded_fs};
//!
//! // Check if a course is downloaded
//! let storage_path = Path::new("/home/user/.ocw-offline");
//! let is_downloaded = is_course_downloaded_fs(storage_path, "6-001-fall-2023");
//!
//! // Check if a video is downloaded
//! let video_path = Path::new("/home/user/.ocw-offline/courses/6-001/videos/lecture-01.mp4");
//! let is_downloaded = is_video_downloaded_fs(video_path);
//! ```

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

// ============================================================================
// Filesystem-Based Download State Detection
//
// These functions implement the filesystem-as-source-of-truth approach for
// determining download state. They replace the deprecated database-based
// state tracking to eliminate synchronization bugs.
// ============================================================================

/// Check if a course is downloaded by verifying the ZIP file exists on disk
///
/// This is the primary function for determining course download state. It checks the filesystem
/// directly rather than querying the database, ensuring the returned state always matches reality.
///
/// The function performs two checks:
/// 1. File exists at the expected path: `{storage_path}/courses/{course_slug}.zip`
/// 2. File has non-zero size (> 0 bytes) to detect incomplete/failed downloads
///
/// # Arguments
///
/// * `storage_path` - Root storage directory path (e.g., `~/.ocw-offline`)
/// * `course_slug` - Course slug identifier extracted from the URL (e.g., "6-001-fall-2023")
///
/// # Returns
///
/// * `true` - Course ZIP file exists and has size > 0 bytes
/// * `false` - File doesn't exist, has 0 bytes, or filesystem error occurred
///
/// # Error Handling
///
/// Returns `false` on any filesystem error (permissions, I/O) as a safe default.
/// This ensures the UI never incorrectly shows content as "downloaded" when it isn't accessible.
///
/// # Examples
///
/// ```rust,ignore
/// use std::path::Path;
/// use crate::download_state::is_course_downloaded_fs;
///
/// let storage = Path::new("/home/user/.ocw-offline");
/// if is_course_downloaded_fs(storage, "6-001-spring-2020") {
///     println!("Course is downloaded!");
/// }
/// ```
pub fn is_course_downloaded_fs(storage_path: &std::path::Path, course_slug: &str) -> bool {
    let zip_path = get_course_download_path_fs(storage_path, course_slug);

    // Check if file exists and has non-zero size
    match zip_path.metadata() {
        Ok(metadata) => metadata.is_file() && metadata.len() > 0,
        Err(_) => false, // File doesn't exist or permission error - treat as not downloaded
    }
}

/// Check if a video is downloaded by verifying the file exists on disk
///
/// Used by the `get_course_videos` Tauri command to determine video download state.
/// Unlike courses (which have a predictable path), videos have their paths stored
/// in the database `file_path` field, so this function takes the full path.
///
/// # Arguments
///
/// * `file_path` - Full absolute path to the video file (from database `file_path` field)
///
/// # Returns
///
/// * `true` - Video file exists and has size > 0 bytes
/// * `false` - File doesn't exist, has 0 bytes, or filesystem error occurred
///
/// # Error Handling
///
/// Returns `false` on any filesystem error (permissions, I/O) as a safe default.
///
/// # Examples
///
/// ```rust,ignore
/// use std::path::Path;
/// use crate::download_state::is_video_downloaded_fs;
///
/// let video_path = Path::new("/home/user/.ocw-offline/courses/6-001/videos/lecture-01.mp4");
/// if is_video_downloaded_fs(video_path) {
///     println!("Video is downloaded!");
/// }
/// ```
pub fn is_video_downloaded_fs(file_path: &std::path::Path) -> bool {
    match file_path.metadata() {
        Ok(metadata) => metadata.is_file() && metadata.len() > 0,
        Err(_) => false, // File doesn't exist or permission error - treat as not downloaded
    }
}

/// Construct the expected filesystem path for a course ZIP file
///
/// This function builds the path where course ZIP files are stored following the
/// application's storage convention: `{storage_path}/courses/{course_slug}.zip`
///
/// # Arguments
///
/// * `storage_path` - Root storage directory path (e.g., `~/.ocw-offline`)
/// * `course_slug` - Course slug identifier from URL (e.g., "6-001-spring-2020")
///
/// # Returns
///
/// PathBuf pointing to `{storage_path}/courses/{course_slug}.zip`
///
/// # Note
///
/// This function only constructs the path; it does NOT check if the file exists.
/// Use `is_course_downloaded_fs()` to check existence.
///
/// # Examples
///
/// ```rust,ignore
/// use std::path::Path;
/// use crate::download_state::get_course_download_path_fs;
///
/// let storage = Path::new("/home/user/.ocw-offline");
/// let path = get_course_download_path_fs(storage, "6-001-fall-2023");
/// // Returns: /home/user/.ocw-offline/courses/6-001-fall-2023.zip
/// ```
pub fn get_course_download_path_fs(storage_path: &std::path::Path, course_slug: &str) -> PathBuf {
    storage_path
        .join("courses")
        .join(format!("{}.zip", course_slug))
}

/// Download completeness state for filesystem-based detection
///
/// Represents the three possible states of a course download from the filesystem perspective.
/// Currently, only `Complete` and `None` are used; `Partial` is reserved for future
/// implementation of resumable downloads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DownloadCompletenessState {
    /// Download is complete - file exists and has size > 0
    Complete,
    /// Download is partial (reserved for future resumable download support)
    Partial,
    /// Not downloaded - file doesn't exist or has 0 bytes
    None,
}

/// Determine download completeness state for a course by checking the filesystem
///
/// This is a higher-level alternative to `is_course_downloaded_fs()` that returns an
/// enum instead of a boolean, allowing for future partial download detection.
///
/// # Arguments
///
/// * `course_path` - Full path to the course ZIP file (from `get_course_download_path_fs()`)
///
/// # Returns
///
/// * `DownloadCompletenessState::Complete` - File exists and has size > 0
/// * `DownloadCompletenessState::None` - File doesn't exist, has 0 bytes, or error occurred
///
/// # Note
///
/// `DownloadCompletenessState::Partial` is not currently returned but may be used in
/// future versions to support resumable downloads.
///
/// # Examples
///
/// ```rust,ignore
/// use std::path::Path;
/// use crate::download_state::{get_course_download_path_fs, get_download_completeness_fs, DownloadCompletenessState};
///
/// let storage = Path::new("/home/user/.ocw-offline");
/// let course_path = get_course_download_path_fs(storage, "6-001-fall-2023");
///
/// match get_download_completeness_fs(&course_path) {
///     DownloadCompletenessState::Complete => println!("Downloaded!"),
///     DownloadCompletenessState::None => println!("Not downloaded"),
///     DownloadCompletenessState::Partial => println!("Partially downloaded"),
/// }
/// ```
pub fn get_download_completeness_fs(course_path: &std::path::Path) -> DownloadCompletenessState {
    match course_path.metadata() {
        Ok(metadata) if metadata.is_file() && metadata.len() > 0 => {
            DownloadCompletenessState::Complete
        }
        _ => DownloadCompletenessState::None,
    }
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

    // ========================================================================
    // Tests for Filesystem-Based Download State Detection
    // ========================================================================

    #[test]
    fn test_is_course_downloaded_fs_exists() {
        use std::fs;
        use tempfile::TempDir;

        let temp_dir = TempDir::new().unwrap();
        let storage_path = temp_dir.path();
        let courses_dir = storage_path.join("courses");
        fs::create_dir_all(&courses_dir).unwrap();

        let zip_path = courses_dir.join("6-001.zip");
        fs::write(&zip_path, b"fake zip content").unwrap();

        assert!(is_course_downloaded_fs(storage_path, "6-001"));
    }

    #[test]
    fn test_is_course_downloaded_fs_missing() {
        use tempfile::TempDir;

        let temp_dir = TempDir::new().unwrap();
        let storage_path = temp_dir.path();

        assert!(!is_course_downloaded_fs(storage_path, "6-001"));
    }

    #[test]
    fn test_is_course_downloaded_fs_zero_bytes() {
        use std::fs;
        use tempfile::TempDir;

        let temp_dir = TempDir::new().unwrap();
        let storage_path = temp_dir.path();
        let courses_dir = storage_path.join("courses");
        fs::create_dir_all(&courses_dir).unwrap();

        let zip_path = courses_dir.join("6-001.zip");
        fs::write(&zip_path, b"").unwrap();

        assert!(!is_course_downloaded_fs(storage_path, "6-001"));
    }

    #[test]
    fn test_is_course_downloaded_fs_directory_not_file() {
        use std::fs;
        use tempfile::TempDir;

        let temp_dir = TempDir::new().unwrap();
        let storage_path = temp_dir.path();
        let courses_dir = storage_path.join("courses");
        fs::create_dir_all(&courses_dir).unwrap();

        // Create a directory with the same name as the expected zip file
        let fake_zip_dir = courses_dir.join("6-001.zip");
        fs::create_dir(&fake_zip_dir).unwrap();

        assert!(!is_course_downloaded_fs(storage_path, "6-001"));
    }

    #[test]
    fn test_is_video_downloaded_fs_exists() {
        use std::fs;
        use std::path::Path;
        use tempfile::TempDir;

        let temp_dir = TempDir::new().unwrap();
        let video_path = temp_dir.path().join("lecture-01.mp4");
        fs::write(&video_path, b"fake video content").unwrap();

        assert!(is_video_downloaded_fs(Path::new(&video_path)));
    }

    #[test]
    fn test_is_video_downloaded_fs_missing() {
        use std::path::Path;
        use tempfile::TempDir;

        let temp_dir = TempDir::new().unwrap();
        let video_path = temp_dir.path().join("lecture-01.mp4");

        assert!(!is_video_downloaded_fs(Path::new(&video_path)));
    }

    #[test]
    fn test_is_video_downloaded_fs_zero_bytes() {
        use std::fs;
        use std::path::Path;
        use tempfile::TempDir;

        let temp_dir = TempDir::new().unwrap();
        let video_path = temp_dir.path().join("lecture-01.mp4");
        fs::write(&video_path, b"").unwrap();

        assert!(!is_video_downloaded_fs(Path::new(&video_path)));
    }

    #[test]
    fn test_get_course_download_path_fs() {
        use std::path::Path;
        use tempfile::TempDir;

        let temp_dir = TempDir::new().unwrap();
        let storage_path = temp_dir.path();

        let path = get_course_download_path_fs(storage_path, "6-001");

        assert_eq!(
            path,
            storage_path.join("courses").join("6-001.zip")
        );
    }

    #[test]
    fn test_get_course_download_path_fs_with_special_chars() {
        use std::path::Path;
        use tempfile::TempDir;

        let temp_dir = TempDir::new().unwrap();
        let storage_path = temp_dir.path();

        let path = get_course_download_path_fs(storage_path, "6-001-fall-2023");

        assert_eq!(
            path,
            storage_path.join("courses").join("6-001-fall-2023.zip")
        );
    }

    #[test]
    fn test_get_download_completeness_fs_complete() {
        use std::fs;
        use tempfile::TempDir;

        let temp_dir = TempDir::new().unwrap();
        let zip_path = temp_dir.path().join("test-course.zip");
        fs::write(&zip_path, b"fake zip content").unwrap();

        let state = get_download_completeness_fs(&zip_path);

        assert_eq!(state, DownloadCompletenessState::Complete);
    }

    #[test]
    fn test_get_download_completeness_fs_none() {
        use tempfile::TempDir;

        let temp_dir = TempDir::new().unwrap();
        let zip_path = temp_dir.path().join("test-course.zip");

        let state = get_download_completeness_fs(&zip_path);

        assert_eq!(state, DownloadCompletenessState::None);
    }

    #[test]
    fn test_get_download_completeness_fs_zero_bytes() {
        use std::fs;
        use tempfile::TempDir;

        let temp_dir = TempDir::new().unwrap();
        let zip_path = temp_dir.path().join("test-course.zip");
        fs::write(&zip_path, b"").unwrap();

        let state = get_download_completeness_fs(&zip_path);

        assert_eq!(state, DownloadCompletenessState::None);
    }
}
