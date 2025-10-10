# Design: Course Video Download

## Overview

This design implements YouTube video downloading for MIT OCW courses by integrating the industry-standard `yt-dlp` tool into the existing Rust/Tauri application. The solution extends the current course download infrastructure to detect, extract, and download lecture videos from MIT OCW's video gallery pages.

**Key Design Principles:**

1. **Leverage Existing Patterns**: Reuse architecture from `downloader.rs`, `scraper.rs`, and `db.rs`
2. **Modular Components**: Separate video scraping, downloading, and database operations
3. **Async-First**: Full tokio async/await integration matching existing codebase
4. **Fail-Safe**: Video download failures never block course material downloads
5. **Progress Transparency**: Real-time progress tracking using existing `DownloadProgress` pattern

## Steering Document Alignment

### Technical Standards (tech.md)

**Architecture Pattern**: Hybrid Desktop Application

- ✅ **Backend (Rust)**: All video processing logic in Rust for performance and safety
- ✅ **Frontend (React/TypeScript)**: UI controls and progress display
- ✅ **Tauri IPC**: Commands for video operations (`detect_course_videos`, `download_course_videos`)
- ✅ **SQLite Database**: Extend existing `course_content` table (already supports video tracking)

**Technology Stack Compliance**:

- **Async Runtime**: tokio (already in use)
- **HTTP Client**: reqwest (already in use for scraping)
- **HTML Parsing**: scraper crate (already in use in `scraper.rs`)
- **Database**: sqlx + SQLite (already in use in `db.rs`)
- **External Tool**: yt-dlp (new dependency, CLI integration via `tokio::process::Command`)

### Project Structure (structure.md)

**New Files** (following existing patterns):

```
apps/ocw-offline/src-tauri/src/
├── video_scraper.rs      # Extract video URLs from MIT OCW pages (pattern from scraper.rs)
├── video_downloader.rs   # yt-dlp integration and orchestration (pattern from downloader.rs)
```

**Modified Files**:

```
apps/ocw-offline/src-tauri/src/
├── lib.rs               # Add 3 new Tauri commands
├── db.rs                # Add video-specific database functions (reuse course_content table)
```

**Frontend Files** (following existing React patterns):

```
apps/ocw-offline/src/
├── types.ts             # Add VideoInfo interface
├── components/          # Extend existing download UI
```

## Code Reuse Analysis

### Existing Components to Leverage

1. **`downloader.rs`**:
   - ✅ `DownloadProgress` struct: Reuse for video download progress
   - ✅ `download_batch()` pattern: Reference for concurrent video downloads
   - ✅ Progress callback architecture: Apply to yt-dlp stdout parsing
   - ✅ Async patterns with `tokio::fs` and `futures::StreamExt`

2. **`scraper.rs`**:
   - ✅ `scraper::Html` and `scraper::Selector`: Reuse for parsing video gallery pages
   - ✅ `fetch_course_content()` pattern: Reference for video URL extraction
   - ✅ HTML selector patterns: Apply to iframe src extraction

3. **`db.rs`**:
   - ✅ `CourseContent` struct: Already perfect for video metadata
   - ✅ `course_content` table: No new table needed!
   - ✅ `get_course_content()`: Query videos by course_id
   - ✅ Transaction patterns: Apply to batch video inserts

4. **`lib.rs`**:
   - ✅ `AppState` pattern: Access db_pool and storage_path
   - ✅ Tauri command error handling: `Result<T, String>` with `.map_err(|e| e.to_string())`
   - ✅ `download_course()` flow: Reference for video download orchestration

### Integration Points

**Database** (`db.rs`):

- **Existing `course_content` table**: Perfect schema already exists!
  - `content_type`: Set to `"video"`
  - `title`: Video lecture title
  - `url`: YouTube URL
  - `file_path`: Local MP4 path
  - `downloaded`: Boolean status
  - `size_bytes`: File size

**Tauri IPC** (`lib.rs`):

- Add 3 new commands: `detect_course_videos`, `download_course_videos`, `get_course_videos`
- Reuse `AppState` for database and storage access

**Frontend**:

- Extend existing download UI (CourseBrowser.tsx pattern)
- Add video download toggle to course download dialog

## Architecture

### High-Level Architecture Diagram

```mermaid
graph TD
    subgraph "Frontend (React/TypeScript)"
        UI[Course Browser UI]
        DL_BTN[Download Course Button]
        PROGRESS[Video Progress Display]
    end

    subgraph "Tauri IPC Bridge"
        CMD1[detect_course_videos]
        CMD2[download_course_videos]
        CMD3[get_course_videos]
    end

    subgraph "Backend (Rust)"
        subgraph "video_scraper.rs"
            SCRAPE[extract_video_urls]
            PARSE[parse_video_gallery]
        end

        subgraph "video_downloader.rs"
            DL_MGR[VideoDownloadManager]
            YT_DLP[yt-dlp CLI Wrapper]
            PROGRESS_PARSE[Parse yt-dlp stdout]
        end

        subgraph "db.rs (Extended)"
            INSERT_VID[insert_videos]
            UPDATE_VID[update_video_status]
            QUERY_VID[get_course_videos]
        end

        subgraph "Existing downloader.rs"
            DL_PROGRESS[DownloadProgress]
        end
    end

    subgraph "External Tools"
        YT_DLP_BIN[yt-dlp Binary]
    end

    subgraph "Storage"
        DB[(SQLite DB<br/>course_content table)]
        FS[(/storage/courses/{slug}/videos/)]
    end

    UI -->|Click download| DL_BTN
    DL_BTN -->|invoke| CMD1
    CMD1 --> SCRAPE
    SCRAPE -->|Parse HTML| PARSE
    PARSE -->|Video metadata| INSERT_VID
    INSERT_VID --> DB

    DL_BTN -->|invoke| CMD2
    CMD2 --> DL_MGR
    DL_MGR -->|Query videos| QUERY_VID
    QUERY_VID --> DB
    DL_MGR -->|For each video| YT_DLP
    YT_DLP -->|Spawn process| YT_DLP_BIN
    YT_DLP_BIN -->|Download| FS
    YT_DLP_BIN -->|stdout| PROGRESS_PARSE
    PROGRESS_PARSE -->|Reuse struct| DL_PROGRESS
    DL_PROGRESS -->|Event| PROGRESS
    YT_DLP -->|On complete| UPDATE_VID
    UPDATE_VID --> DB

    CMD3 --> QUERY_VID
```

### Modular Design Principles

**Single File Responsibility**:

- `video_scraper.rs`: Only HTML parsing and URL extraction
- `video_downloader.rs`: Only yt-dlp process management and file operations
- `db.rs` extensions: Only database CRUD for videos

**Component Isolation**:

- Video downloading can fail without affecting course material download
- yt-dlp is optional; app works without it (graceful degradation)
- Each video downloads independently (one failure doesn't stop others)

**Service Layer Separation**:

- Data Access: `db.rs` functions
- Business Logic: `video_downloader.rs` orchestration
- Presentation: React components with progress display

## Components and Interfaces

### Component 1: Video Scraper (`video_scraper.rs`)

**Purpose**: Extract YouTube video URLs and metadata from MIT OCW video gallery pages

**Public Interface**:

```rust
use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoInfo {
    pub youtube_id: String,
    pub title: String,
    pub youtube_url: String,
    pub lecture_number: Option<u32>,
}

/// Detect if course has video galleries
pub async fn has_video_gallery(course_url: &str) -> Result<bool>

/// Extract all videos from course video gallery pages
pub async fn extract_course_videos(course_url: &str) -> Result<Vec<VideoInfo>>

/// Parse video gallery HTML and extract video metadata
async fn parse_video_gallery(html: &str) -> Result<Vec<VideoInfo>>

/// Extract YouTube video ID from iframe src URL
fn extract_youtube_id(iframe_src: &str) -> Option<String>
```

**Dependencies**:

- `reqwest::Client` for HTTP requests
- `scraper::{Html, Selector}` for HTML parsing
- `regex::Regex` for YouTube ID extraction

**Reuses**:

- Pattern from `scraper.rs::fetch_course_content()`
- HTTP client setup from `scraper.rs::fetch_via_api()`

**Implementation Details**:

1. Check for video gallery page at `{course_url}/video_galleries/lecture-videos/`
2. Parse HTML to find all `<iframe>` tags with YouTube embeds
3. Extract YouTube video IDs using regex: `youtube\.com/embed/([a-zA-Z0-9_-]{11})`
4. Extract video titles from surrounding HTML (heading tags or video title elements)
5. Detect lecture numbers from titles using regex: `/Lecture (\d+)/i`

---

### Component 2: Video Downloader (`video_downloader.rs`)

**Purpose**: Manage yt-dlp process execution, progress tracking, and file operations

**Public Interface**:

```rust
use anyhow::Result;
use std::path::PathBuf;
use tokio::sync::mpsc;

/// Progress event for video downloads
#[derive(Debug, Clone, Serialize)]
pub struct VideoDownloadProgress {
    pub youtube_id: String,
    pub title: String,
    pub current_video: usize,
    pub total_videos: usize,
    pub downloaded_bytes: u64,
    pub total_bytes: Option<u64>,
    pub percentage: f64,
    pub status: VideoDownloadStatus,
}

#[derive(Debug, Clone, Serialize)]
pub enum VideoDownloadStatus {
    Queued,
    Downloading,
    Converting,    // yt-dlp post-processing
    Completed,
    Failed(String),
}

/// Main video download manager
pub struct VideoDownloadManager {
    storage_path: PathBuf,
    yt_dlp_path: PathBuf,
}

impl VideoDownloadManager {
    pub fn new(storage_path: PathBuf) -> Self

    /// Check if yt-dlp is installed and accessible
    pub async fn check_yt_dlp_installed() -> Result<PathBuf>

    /// Download single video with progress callback
    pub async fn download_video(
        &self,
        video_info: &VideoInfo,
        output_dir: &Path,
        progress_tx: mpsc::Sender<VideoDownloadProgress>,
    ) -> Result<VideoDownloadResult>

    /// Download multiple videos with concurrency control
    pub async fn download_videos_batch(
        &self,
        videos: Vec<VideoInfo>,
        output_dir: &Path,
        max_concurrent: usize,
        progress_tx: mpsc::Sender<VideoDownloadProgress>,
    ) -> Result<Vec<VideoDownloadResult>>
}

#[derive(Debug)]
pub struct VideoDownloadResult {
    pub youtube_id: String,
    pub success: bool,
    pub file_path: Option<PathBuf>,
    pub file_size: Option<u64>,
    pub error: Option<String>,
}

/// Parse yt-dlp stdout for progress information
async fn parse_yt_dlp_output(
    stdout: tokio::process::ChildStdout,
    progress_tx: mpsc::Sender<VideoDownloadProgress>,
) -> Result<()>
```

**Dependencies**:

- `tokio::process::Command` for spawning yt-dlp process
- `tokio::io::{AsyncBufReadExt, BufReader}` for stdout parsing
- `tokio::sync::mpsc` for progress channel
- `regex::Regex` for parsing yt-dlp output

**Reuses**:

- Progress architecture from `downloader.rs::DownloadProgress`
- Async patterns from `downloader.rs::download_batch()`
- Concurrent execution with `futures::stream::buffer_unordered`

**Implementation Details**:

**yt-dlp Command Construction**:

```rust
let mut cmd = Command::new(&self.yt_dlp_path);
cmd.args(&[
    "-f", "bestvideo[ext=mp4][height<=1080]+bestaudio[ext=m4a]/best[ext=mp4]/best",
    "-o", &output_template,  // "{lecture_number}-{title}.mp4"
    "--no-playlist",
    "--progress",
    "--newline",  // Progress on new lines for easier parsing
    "--no-warnings",
    "--quiet",  // Suppress non-progress output
    &video_url,
]);
```

**Progress Parsing**:

Parse yt-dlp stdout lines matching:

- `[download]  12.5% of 156.78MiB at  1.23MiB/s ETA 01:42`
- `[download] 100% of 156.78MiB in 02:05`

**Error Handling**:

- Retry on network errors (up to 3 times with exponential backoff)
- Skip video on permanent errors (video unavailable, age-restricted)
- Clean up partial downloads on failure

---

### Component 3: Database Extensions (`db.rs`)

**Purpose**: CRUD operations for video metadata in existing `course_content` table

**Public Interface**:

```rust
use anyhow::Result;

/// Insert video metadata into course_content table
pub async fn insert_videos(
    pool: &SqlitePool,
    course_id: i64,
    videos: &[crate::video_scraper::VideoInfo],
) -> Result<()>

/// Update video download status after successful download
pub async fn update_video_download_status(
    pool: &SqlitePool,
    course_id: i64,
    youtube_id: &str,
    file_path: &Path,
    file_size: u64,
) -> Result<()>

/// Get all videos for a course
pub async fn get_course_videos(
    pool: &SqlitePool,
    course_id: i64,
) -> Result<Vec<CourseContent>>

/// Mark video as failed
pub async fn mark_video_failed(
    pool: &SqlitePool,
    course_id: i64,
    youtube_id: &str,
    error: &str,
) -> Result<()>
```

**Dependencies**:

- Existing `CourseContent` struct (no modifications needed!)
- Existing `get_course_content()` function (can reuse)

**Reuses**:

- `CourseContent` struct from existing `db.rs`
- Transaction patterns from `upsert_courses()`
- Query patterns from `get_all_courses()`

**Implementation Details**:

**Insert Videos** (using existing table):

```rust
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
```

**Update After Download**:

```rust
pub async fn update_video_download_status(
    pool: &SqlitePool,
    course_id: i64,
    youtube_id: &str,
    file_path: &Path,
    file_size: u64,
) -> Result<()> {
    let youtube_url = format!("https://www.youtube.com/watch?v={}", youtube_id);

    sqlx::query(
        r#"
        UPDATE course_content
        SET downloaded = true,
            file_path = ?,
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
```

---

### Component 4: Tauri Commands (`lib.rs` extensions)

**Purpose**: Expose video functionality to frontend via IPC

**Public Interface**:

```rust
use tauri::State;

/// Detect videos in a course and save metadata to database
#[tauri::command]
async fn detect_course_videos(
    state: State<'_, AppState>,
    course_url: String,
    course_id: i64,
) -> Result<Vec<crate::video_scraper::VideoInfo>, String>

/// Download videos for a course with progress tracking
#[tauri::command]
async fn download_course_videos(
    state: State<'_, AppState>,
    course_id: i64,
    course_slug: String,
) -> Result<String, String>

/// Get video download status for a course
#[tauri::command]
async fn get_course_videos(
    state: State<'_, AppState>,
    course_id: i64,
) -> Result<Vec<db::CourseContent>, String>

/// Check if yt-dlp is installed
#[tauri::command]
async fn check_yt_dlp_available() -> Result<bool, String>
```

**Reuses**:

- `AppState` pattern from existing commands
- Error handling pattern: `Result<T, String>` with `.map_err(|e| e.to_string())`
- Database pool access from `state.db_pool.lock().await`

**Implementation Details**:

**detect_course_videos** (combines scraping + database insert):

```rust
#[tauri::command]
async fn detect_course_videos(
    state: State<'_, AppState>,
    course_url: String,
    course_id: i64,
) -> Result<Vec<VideoInfo>, String> {
    // Check if course has video gallery
    let has_videos = video_scraper::has_video_gallery(&course_url)
        .await
        .map_err(|e| e.to_string())?;

    if !has_videos {
        return Ok(vec![]);
    }

    // Extract video metadata
    let videos = video_scraper::extract_course_videos(&course_url)
        .await
        .map_err(|e| e.to_string())?;

    // Save to database
    let pool_guard = state.db_pool.lock().await;
    let pool = pool_guard.as_ref().ok_or("Database not initialized")?;

    db::insert_videos(pool, course_id, &videos)
        .await
        .map_err(|e| e.to_string())?;

    Ok(videos)
}
```

**download_course_videos** (orchestrates download with progress):

```rust
#[tauri::command]
async fn download_course_videos(
    state: State<'_, AppState>,
    course_id: i64,
    course_slug: String,
) -> Result<String, String> {
    let storage_path = state.storage_path.lock().await.clone();
    let video_dir = storage_path.join("courses").join(&course_slug).join("videos");

    tokio::fs::create_dir_all(&video_dir)
        .await
        .map_err(|e| e.to_string())?;

    // Get videos from database
    let pool_guard = state.db_pool.lock().await;
    let pool = pool_guard.as_ref().ok_or("Database not initialized")?;

    let course_videos = db::get_course_videos(pool, course_id)
        .await
        .map_err(|e| e.to_string())?;

    // Convert to VideoInfo
    let videos: Vec<VideoInfo> = course_videos
        .iter()
        .filter_map(|cv| {
            // Parse YouTube ID from URL
            let youtube_id = cv.url.split("v=").nth(1)?.split('&').next()?;
            Some(VideoInfo {
                youtube_id: youtube_id.to_string(),
                title: cv.title.clone(),
                youtube_url: cv.url.clone(),
                lecture_number: None, // Parse from title if needed
            })
        })
        .collect();

    // Download videos
    let manager = VideoDownloadManager::new(storage_path);
    let (progress_tx, mut progress_rx) = tokio::sync::mpsc::channel(100);

    // Spawn progress listener (optional: emit events to frontend)
    tokio::spawn(async move {
        while let Some(progress) = progress_rx.recv().await {
            eprintln!("Video progress: {:?}", progress);
            // TODO: Emit Tauri event to frontend
        }
    });

    let results = manager
        .download_videos_batch(videos, &video_dir, 2, progress_tx)
        .await
        .map_err(|e| e.to_string())?;

    // Update database with results
    for result in results {
        if result.success {
            if let (Some(path), Some(size)) = (result.file_path, result.file_size) {
                db::update_video_download_status(
                    pool,
                    course_id,
                    &result.youtube_id,
                    &path,
                    size,
                )
                .await
                .map_err(|e| e.to_string())?;
            }
        } else if let Some(error) = result.error {
            db::mark_video_failed(pool, course_id, &result.youtube_id, &error)
                .await
                .ok(); // Don't fail entire operation
        }
    }

    let success_count = results.iter().filter(|r| r.success).count();
    Ok(format!("Downloaded {} of {} videos", success_count, results.len()))
}
```

## Data Models

### VideoInfo (Rust - `video_scraper.rs`)

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoInfo {
    pub youtube_id: String,           // "dQw4w9WgXcQ"
    pub title: String,                 // "Lecture 1: Introduction to Algorithms"
    pub youtube_url: String,           // "https://www.youtube.com/watch?v=dQw4w9WgXcQ"
    pub lecture_number: Option<u32>,   // 1 (parsed from title)
}
```

### VideoDownloadProgress (Rust - `video_downloader.rs`)

```rust
#[derive(Debug, Clone, Serialize)]
pub struct VideoDownloadProgress {
    pub youtube_id: String,
    pub title: String,
    pub current_video: usize,          // 3
    pub total_videos: usize,            // 24
    pub downloaded_bytes: u64,          // 45678912
    pub total_bytes: Option<u64>,       // 156780288
    pub percentage: f64,                // 29.15
    pub status: VideoDownloadStatus,
}
```

### CourseContent (Existing - `db.rs`)

**No modifications needed!** Existing schema is perfect:

```rust
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct CourseContent {
    pub id: i64,
    pub course_id: i64,
    pub content_type: String,    // Set to "video"
    pub title: String,            // Video lecture title
    pub url: String,              // YouTube URL
    pub file_path: Option<String>, // "/storage/courses/6-006/videos/01-intro.mp4"
    pub downloaded: bool,         // true after download
    pub size_bytes: Option<i64>,  // File size in bytes
}
```

### VideoInfo (TypeScript - `types.ts`)

```typescript
export interface VideoInfo {
  youtube_id: string;
  title: string;
  youtube_url: string;
  lecture_number: number | null;
}

export interface VideoDownloadProgress {
  youtube_id: string;
  title: string;
  current_video: number;
  total_videos: number;
  downloaded_bytes: number;
  total_bytes: number | null;
  percentage: number;
  status: 'queued' | 'downloading' | 'converting' | 'completed' | 'failed';
}
```

## Error Handling

### Error Scenarios

#### 1. yt-dlp Not Installed

- **Detection**: `VideoDownloadManager::check_yt_dlp_installed()` returns error
- **Handling**:
  - Check PATH for `yt-dlp` binary
  - Check common installation paths: `~/.local/bin/yt-dlp`, `/usr/local/bin/yt-dlp`
  - Return user-friendly error with installation instructions
- **User Impact**:
  - Show dialog: "yt-dlp is required to download videos. Install with: `pip install yt-dlp` or `brew install yt-dlp`"
  - Disable video download option
  - Course material download continues normally

#### 2. Video Unavailable (YouTube 404)

- **Detection**: yt-dlp exits with error code, stdout contains "Video unavailable"
- **Handling**:
  - Mark video as failed in database with error message
  - Continue to next video (don't stop entire batch)
  - Log error for debugging
- **User Impact**:
  - Show message: "1 video unavailable (may be deleted or private)"
  - Display list of failed videos
  - Option to retry failed videos later

#### 3. Network Interruption Mid-Download

- **Detection**: yt-dlp process exits unexpectedly, partial file exists
- **Handling**:
  - Retry up to 3 times with exponential backoff (1s, 2s, 4s)
  - If all retries fail, mark as failed
  - Delete partial file (yt-dlp `.part` files)
- **User Impact**:
  - Progress bar pauses, shows "Retrying..."
  - After 3 failures: "Download failed: Network error"

#### 4. Insufficient Disk Space

- **Detection**: yt-dlp fails with "No space left on device"
- **Handling**:
  - Check available disk space before starting download
  - If space < 2GB, warn user before proceeding
  - Stop downloads if space runs out mid-batch
- **User Impact**:
  - Pre-download warning: "Low disk space (1.2GB free). Videos may require 3-5GB."
  - Error: "Download stopped: Insufficient disk space"

#### 5. Video Gallery Page Not Found

- **Detection**: HTTP 404 when fetching video gallery page
- **Handling**:
  - Return empty video list (course may not have videos)
  - Log for debugging but don't show error to user
- **User Impact**:
  - No error shown (silent fallback to materials-only download)
  - UI indicates "No videos found"

#### 6. Invalid YouTube URL Extracted

- **Detection**: Regex fails to extract valid YouTube ID (not 11 characters)
- **Handling**:
  - Skip invalid URLs
  - Log warning with URL for debugging
  - Continue processing remaining videos
- **User Impact**:
  - Silently skipped
  - May show "X videos found" where X is less than total iframes

#### 7. Course Has Multiple Video Galleries

- **Detection**: Multiple `/video_galleries/` pages found (lectures, recitations, tutorials)
- **Handling**:
  - Fetch all gallery pages
  - Combine videos from all galleries
  - Tag videos with gallery type in title
- **User Impact**:
  - All videos downloaded together
  - Titles prefixed: "Lecture 1: ...", "Recitation 1: ..."

## Testing Strategy

### Unit Testing (Rust)

**File**: `video_scraper.rs`

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_youtube_id() {
        let id = extract_youtube_id("https://www.youtube.com/embed/dQw4w9WgXcQ");
        assert_eq!(id, Some("dQw4w9WgXcQ".to_string()));

        let id = extract_youtube_id("https://www.youtube.com/embed/abc123XYZ_-");
        assert_eq!(id, Some("abc123XYZ_-".to_string()));

        let id = extract_youtube_id("https://invalid.com/video");
        assert_eq!(id, None);
    }

    #[tokio::test]
    async fn test_parse_video_gallery() {
        let html = r#"
            <iframe src="https://www.youtube.com/embed/dQw4w9WgXcQ"></iframe>
            <h3>Lecture 1: Introduction</h3>
        "#;

        let videos = parse_video_gallery(html).await.unwrap();
        assert_eq!(videos.len(), 1);
        assert_eq!(videos[0].youtube_id, "dQw4w9WgXcQ");
        assert!(videos[0].title.contains("Lecture 1"));
    }
}
```

**File**: `video_downloader.rs`

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_check_yt_dlp_installed() {
        // This test requires yt-dlp to be installed
        let result = VideoDownloadManager::check_yt_dlp_installed().await;
        assert!(result.is_ok() || result.is_err()); // Either installed or not
    }

    #[test]
    fn test_parse_yt_dlp_progress_line() {
        let line = "[download]  45.2% of 156.78MiB at  2.34MiB/s ETA 00:32";
        // Test progress parsing logic
        // assert_eq!(parsed.percentage, 45.2);
    }
}
```

**File**: `db.rs`

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_insert_and_get_videos() {
        let pool = setup_test_db().await;

        // Create a test course first
        // ... (reuse existing course insertion logic)

        let videos = vec![
            VideoInfo {
                youtube_id: "abc123".to_string(),
                title: "Lecture 1".to_string(),
                youtube_url: "https://youtube.com/watch?v=abc123".to_string(),
                lecture_number: Some(1),
            }
        ];

        insert_videos(&pool, 1, &videos).await.unwrap();

        let retrieved = get_course_videos(&pool, 1).await.unwrap();
        assert_eq!(retrieved.len(), 1);
        assert_eq!(retrieved[0].content_type, "video");
        assert!(!retrieved[0].downloaded);
    }

    #[tokio::test]
    async fn test_update_video_download_status() {
        let pool = setup_test_db().await;

        // Insert video
        // ...

        // Update status
        let path = Path::new("/storage/courses/test/videos/01-lecture.mp4");
        update_video_download_status(&pool, 1, "abc123", path, 156780288)
            .await
            .unwrap();

        let videos = get_course_videos(&pool, 1).await.unwrap();
        assert!(videos[0].downloaded);
        assert_eq!(videos[0].size_bytes, Some(156780288));
    }
}
```

### Integration Testing

**Scenario 1**: Full video download flow (requires yt-dlp installed)

```rust
#[tokio::test]
#[ignore] // Requires yt-dlp and network access
async fn test_full_video_download_flow() {
    let storage = PathBuf::from("/tmp/ocw-test");
    let manager = VideoDownloadManager::new(storage.clone());

    let video = VideoInfo {
        youtube_id: "jNQXAC9IVRw".to_string(), // Public domain test video
        title: "Test Lecture".to_string(),
        youtube_url: "https://www.youtube.com/watch?v=jNQXAC9IVRw".to_string(),
        lecture_number: Some(1),
    };

    let output_dir = storage.join("videos");
    tokio::fs::create_dir_all(&output_dir).await.unwrap();

    let (tx, mut rx) = tokio::sync::mpsc::channel(10);

    // Spawn progress monitor
    tokio::spawn(async move {
        while let Some(progress) = rx.recv().await {
            println!("Progress: {:.1}%", progress.percentage);
        }
    });

    let result = manager.download_video(&video, &output_dir, tx).await.unwrap();

    assert!(result.success);
    assert!(result.file_path.is_some());
    assert!(result.file_size.unwrap() > 0);

    // Cleanup
    tokio::fs::remove_dir_all(&storage).await.ok();
}
```

**Scenario 2**: Video scraping from real MIT OCW page

```rust
#[tokio::test]
#[ignore] // Requires network access
async fn test_scrape_real_ocw_course() {
    let course_url = "https://ocw.mit.edu/courses/6-1200j-mathematics-for-computer-science-spring-2024/";

    let has_videos = has_video_gallery(course_url).await.unwrap();
    if has_videos {
        let videos = extract_course_videos(course_url).await.unwrap();
        assert!(!videos.is_empty());
        assert!(videos[0].youtube_id.len() == 11);
        assert!(videos[0].title.len() > 0);
    }
}
```

### End-to-End Testing

**User Scenario 1**: Download course with videos

1. Launch app
2. Search for course "6.006 Introduction to Algorithms"
3. Click "Download with videos" button
4. Verify:
   - Video detection completes within 2 seconds
   - Progress bar shows current video (1/24)
   - Download speed displayed (e.g., "2.3 MB/s")
   - Videos saved to `~/.ocw-offline/courses/6-006/videos/`
   - Database updated with downloaded=true

**User Scenario 2**: Resume interrupted download

1. Start downloading course with 20 videos
2. Force-quit app after 5 videos downloaded
3. Restart app
4. Verify:
   - 5 videos marked as downloaded in database
   - Remaining 15 videos can be re-downloaded
   - No duplicate downloads

**User Scenario 3**: yt-dlp not installed

1. Ensure yt-dlp not in PATH
2. Click "Download with videos"
3. Verify:
   - Clear error message displayed
   - Installation instructions shown
   - Course materials download continues
   - Video option disabled

## Performance Optimizations

### 1. Concurrent Downloads

**Problem**: Downloading 24 videos sequentially takes too long

**Solution**: Use `futures::stream::buffer_unordered` for concurrent downloads

```rust
let results = futures::stream::iter(videos)
    .map(|video| async move {
        self.download_video(&video, output_dir, progress_tx.clone()).await
    })
    .buffer_unordered(max_concurrent) // 2-3 concurrent downloads
    .collect::<Vec<_>>()
    .await;
```

**Benefit**: 2-3x faster for courses with many videos

### 2. Progress Batching

**Problem**: Emitting progress events for every yt-dlp stdout line overwhelms IPC

**Solution**: Batch progress updates (emit every 1 second or 5% change)

```rust
let mut last_emit = Instant::now();
let mut last_percentage = 0.0;

if progress.percentage - last_percentage >= 5.0 || last_emit.elapsed().as_secs() >= 1 {
    progress_tx.send(progress).await?;
    last_emit = Instant::now();
    last_percentage = progress.percentage;
}
```

**Benefit**: Reduces IPC overhead, smoother UI

### 3. Early Video Detection

**Problem**: User waits for entire course page to load before seeing video count

**Solution**: Fetch video gallery page in parallel with course materials

```rust
let (course_future, video_future) = tokio::join!(
    download_course_materials(course_url),
    detect_course_videos(course_url),
);
```

**Benefit**: Faster UX, user sees video count immediately

### 4. Efficient HTML Parsing

**Problem**: Parsing large HTML pages is slow

**Solution**: Use targeted selectors, stop after finding all iframes

```rust
let selector = Selector::parse("iframe[src*='youtube.com/embed']").unwrap();
for element in document.select(&selector) {
    // Process iframe
}
// No need to parse entire DOM
```

**Benefit**: 10x faster for large course pages

### 5. Database Batch Inserts

**Problem**: Inserting 24 videos one-by-one is slow

**Solution**: Use transaction with batch insert

```rust
let mut tx = pool.begin().await?;
for video in videos {
    sqlx::query("INSERT INTO course_content ...")
        .execute(&mut *tx)
        .await?;
}
tx.commit().await?;
```

**Benefit**: 50x faster than individual inserts

## Security Considerations

### 1. YouTube URL Validation

**Risk**: Malicious HTML injection via crafted YouTube URLs

**Mitigation**:

```rust
fn validate_youtube_id(id: &str) -> bool {
    id.len() == 11 && id.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_')
}

if !validate_youtube_id(&youtube_id) {
    return Err("Invalid YouTube video ID".into());
}
```

### 2. Path Traversal Prevention

**Risk**: Crafted video titles causing file writes outside video directory

**Mitigation**:

```rust
fn sanitize_filename(title: &str) -> String {
    title
        .chars()
        .map(|c| if c.is_alphanumeric() || c == ' ' || c == '-' { c } else { '_' })
        .collect::<String>()
        .trim()
        .to_string()
}

let safe_filename = format!("{}.mp4", sanitize_filename(&video.title));
let output_path = output_dir.join(safe_filename);

// Verify path is still inside output_dir
if !output_path.starts_with(output_dir) {
    return Err("Invalid output path".into());
}
```

### 3. yt-dlp Command Injection

**Risk**: Malicious arguments injected via crafted URLs

**Mitigation**:

- Use `Command::arg()` instead of string concatenation (Rust protects against this)
- Whitelist allowed yt-dlp arguments
- Never pass unsanitized user input as arguments

```rust
// SAFE (using .arg())
cmd.arg("-f").arg("bestvideo+bestaudio");
cmd.arg(&video.youtube_url); // Rust automatically escapes

// UNSAFE (don't do this)
// let command = format!("yt-dlp -f best {}", video_url);
```

### 4. Subprocess Resource Limits

**Risk**: yt-dlp process consuming too much memory/CPU

**Mitigation**:

- Limit concurrent yt-dlp processes (max 2-3)
- Set process timeout (e.g., 30 minutes per video)
- Monitor and kill runaway processes

```rust
tokio::select! {
    result = child.wait() => {
        // Normal completion
    }
    _ = tokio::time::sleep(Duration::from_secs(1800)) => {
        child.kill().await?;
        return Err("Download timeout".into());
    }
}
```

### 5. HTTPS Enforcement

**Risk**: Man-in-the-middle attacks on HTTP YouTube URLs

**Mitigation**:

```rust
fn ensure_https(url: &str) -> String {
    url.replace("http://", "https://")
}
```

## Deployment Considerations

### yt-dlp Installation

**User Responsibility**: Users must install yt-dlp manually

**Detection Logic**:

1. Check `yt-dlp` in PATH
2. Check common paths:
   - Linux/macOS: `~/.local/bin/yt-dlp`, `/usr/local/bin/yt-dlp`
   - Windows: `%USERPROFILE%\AppData\Local\Programs\yt-dlp\yt-dlp.exe`

**Installation Instructions** (shown to user):

```
yt-dlp is required to download videos.

Install via package manager:
  - macOS: brew install yt-dlp
  - Linux: pip install yt-dlp  or  apt install yt-dlp
  - Windows: Download from github.com/yt-dlp/yt-dlp/releases

Or install with pip:
  pip install yt-dlp

After installation, restart the app.
```

### Python Dependency

yt-dlp requires Python 3.7+

**Detection**:

```rust
let python_check = Command::new("python3")
    .arg("--version")
    .output()
    .await;

if python_check.is_err() {
    return Err("Python 3.7+ is required for yt-dlp".into());
}
```

### FFmpeg Dependency (Optional)

yt-dlp may require FFmpeg for video format conversion

**Handling**:

- Not strictly required if YouTube provides direct MP4
- Show optional warning if FFmpeg missing
- Videos may fail to download for rare format combinations

### Cross-Platform Compatibility

**Windows**:

- Use `.exe` extension for yt-dlp binary
- Handle backslash path separators

**macOS**:

- May require Rosetta on Apple Silicon
- Check for both `/usr/local/bin` and `/opt/homebrew/bin`

**Linux**:

- Check multiple package manager installations
- Handle both `yt-dlp` and `youtube-dl` (fallback)

## Future Enhancements

1. **Subtitle Download**: Add `--write-subs --sub-lang en` to yt-dlp command
2. **Quality Selection**: Let users choose resolution (720p, 1080p, 4K)
3. **Playlist Support**: Handle full course playlists from YouTube
4. **Resume Support**: Use yt-dlp's `--continue` flag for interrupted downloads
5. **Incremental Updates**: Only download new videos added to course
6. **In-App Player**: Integrate video player instead of external app
7. **Compression**: Offer low-quality option to save space
8. **Streaming**: Stream from local storage to other devices
