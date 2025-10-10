# Design: Download Pause/Stop/Resume Control

## Overview

This design implements manual download control (pause, stop, resume) for the MIT OCW Offline application by extending the existing download infrastructure with state management, cancellation tokens, and persistent state storage. The solution integrates seamlessly with both course material downloads and video downloads, providing users with complete control over their download operations.

**Key Design Principles:**

1. **Leverage Existing Architecture**: Extend `downloader.rs` and `video_downloader.rs` without breaking current functionality
2. **State Machine Pattern**: Clear state transitions (active ↔ paused, active/paused → stopped)
3. **Tokio Cancellation**: Use `tokio::sync::CancellationToken` for graceful download interruption
4. **Atomic State Persistence**: Database transactions ensure download state is never corrupted
5. **Resume with Verification**: Verify existing files before resuming to prevent corruption

## Steering Document Alignment

### Technical Standards (tech.md)

**Architecture Pattern**: Hybrid Desktop Application

- ✅ **Backend (Rust)**: All download control logic in Rust for safety and performance
- ✅ **Frontend (React/TypeScript)**: UI controls for pause/stop/resume
- ✅ **Tauri IPC**: Commands for control actions (`pause_download`, `resume_download`, `stop_download`)
- ✅ **SQLite Database**: New `download_state` table for state persistence

**Technology Stack Compliance**:

- **Async Runtime**: tokio (already in use) - add `CancellationToken` for cooperative cancellation
- **HTTP Client**: reqwest (already in use) - use HTTP Range requests for resume
- **Database**: sqlx + SQLite (already in use) - add new table via migration
- **State Management**: Serde JSON for serializing download state

### Project Structure (structure.md)

**New Files** (following existing patterns):

```
apps/ocw-offline/src-tauri/src/
├── download_controller.rs     # Orchestrate pause/stop/resume actions (new)
├── download_state.rs          # Persist and restore download state (new)
```

**Modified Files**:

```
apps/ocw-offline/src-tauri/src/
├── downloader.rs              # Add CancellationToken support, resume from byte offset
├── video_downloader.rs        # Add pause/resume capabilities
├── db.rs                      # Add download_state table and functions
├── lib.rs                     # Add new Tauri commands
```

**Frontend Files** (following existing React patterns):

```
apps/ocw-offline/src/
├── types.ts                   # Add DownloadState interface
├── components/                # Add pause/stop/resume buttons to download UI
```

## Code Reuse Analysis

### Existing Components to Leverage

1. **`downloader.rs`**:
   - ✅ `DownloadProgress` struct: Reuse for progress tracking
   - ✅ `download_file()`: Extend with CancellationToken and resume support
   - ✅ `download_batch()`: Add cancellation to batch downloads
   - ✅ Async patterns with `tokio::fs` and `futures::StreamExt`

2. **`video_downloader.rs`**:
   - ✅ `VideoDownloadManager`: Add pause/resume methods
   - ✅ yt-dlp process management: Add graceful cancellation
   - ✅ Progress tracking: Integrate with pause state

3. **`db.rs`**:
   - ✅ `Course` struct: Add `download_status` field via migration
   - ✅ `get_all_courses()`: Filter by download status
   - ✅ Transaction patterns: Apply to state persistence

4. **`lib.rs`**:
   - ✅ `AppState` pattern: Access db_pool and storage_path
   - ✅ Tauri command error handling: `Result<T, String>`
   - ✅ Mutex patterns for thread-safe state

### Integration Points

**Database** (`db.rs`):

- **New `download_state` table**: Store serialized download state
- **Updated `courses` table**: Add `download_status` enum column
- **Transaction support**: Atomic state updates

**Tauri IPC** (`lib.rs`):

- Add 4 new commands: `pause_download`, `resume_download`, `stop_download`, `get_download_states`
- Reuse `AppState` for database and storage access

**Frontend**:

- Extend download UI with pause/stop/resume buttons
- Display paused state with resume affordance

## Architecture

### High-Level Architecture Diagram

```mermaid
graph TD
    subgraph "Frontend (React/TypeScript)"
        UI[Download UI]
        PAUSE_BTN[Pause Button]
        RESUME_BTN[Resume Button]
        STOP_BTN[Stop Button]
        STATUS[Download Status Display]
    end

    subgraph "Tauri IPC Bridge"
        CMD_PAUSE[pause_download]
        CMD_RESUME[resume_download]
        CMD_STOP[stop_download]
        CMD_GET[get_download_states]
    end

    subgraph "Backend (Rust)"
        subgraph "download_controller.rs (NEW)"
            CONTROLLER[DownloadController]
            STATE_MACHINE[State Machine]
            CANCEL_MGR[Cancellation Manager]
        end

        subgraph "download_state.rs (NEW)"
            SAVE_STATE[save_download_state]
            RESTORE_STATE[restore_download_state]
            VERIFY_FILES[verify_partial_files]
        end

        subgraph "downloader.rs (EXTENDED)"
            DL_FILE[download_file_resumable]
            DL_BATCH[download_batch_cancellable]
            CANCEL_TOKEN[CancellationToken]
        end

        subgraph "video_downloader.rs (EXTENDED)"
            VID_MGR[VideoDownloadManager]
            VID_PAUSE[pause_video_download]
            VID_RESUME[resume_video_download]
        end

        subgraph "db.rs (EXTENDED)"
            DB_STATE[download_state table]
            DB_SAVE[insert_download_state]
            DB_RESTORE[get_download_state]
            DB_DELETE[delete_download_state]
        end
    end

    subgraph "Storage"
        DB[(SQLite DB<br/>download_state table)]
        FS[(/storage/courses/{slug}/)]
    end

    UI --> PAUSE_BTN
    UI --> RESUME_BTN
    UI --> STOP_BTN

    PAUSE_BTN -->|invoke| CMD_PAUSE
    RESUME_BTN -->|invoke| CMD_RESUME
    STOP_BTN -->|invoke| CMD_STOP

    CMD_PAUSE --> CONTROLLER
    CMD_RESUME --> CONTROLLER
    CMD_STOP --> CONTROLLER

    CONTROLLER -->|Get state| STATE_MACHINE
    STATE_MACHINE -->|Transition: active→paused| CANCEL_MGR
    CANCEL_MGR -->|Cancel token| CANCEL_TOKEN
    CANCEL_TOKEN -->|Stop download| DL_FILE
    CANCEL_TOKEN -->|Stop batch| DL_BATCH

    CONTROLLER -->|Save state| SAVE_STATE
    SAVE_STATE -->|Serialize| DB_SAVE
    DB_SAVE --> DB

    CONTROLLER -->|Resume| RESTORE_STATE
    RESTORE_STATE -->|Deserialize| DB_RESTORE
    DB_RESTORE --> DB
    RESTORE_STATE -->|Verify files| VERIFY_FILES
    VERIFY_FILES --> FS

    CONTROLLER -->|Resume download| DL_FILE
    DL_FILE -->|HTTP Range| FS

    CONTROLLER -->|Pause video| VID_PAUSE
    CONTROLLER -->|Resume video| VID_RESUME

    STATUS -->|Poll| CMD_GET
    CMD_GET -->|Query| DB_STATE
```

### Download State Machine

```mermaid
stateDiagram-v2
    [*] --> Queued: User initiates download
    Queued --> Active: Download starts
    Active --> Paused: User clicks pause
    Active --> Stopped: User clicks stop
    Active --> Completed: Download finishes
    Active --> Failed: Network/error
    Paused --> Active: User clicks resume
    Paused --> Stopped: User clicks stop
    Stopped --> Queued: User restarts (fresh start)
    Failed --> Active: Auto-retry
    Completed --> [*]
```

**State Transitions**:

- `Queued` → `Active`: Download begins
- `Active` → `Paused`: User pause action
- `Paused` → `Active`: User resume action
- `Active` → `Stopped`: User stop action
- `Paused` → `Stopped`: User stop from paused state
- `Active` → `Completed`: All files downloaded
- `Active` → `Failed`: Network error or timeout
- `Failed` → `Active`: Automatic retry
- `Stopped` → `Queued`: User restarts download (clears state)

### Modular Design Principles

**Single File Responsibility**:

- `download_controller.rs`: Orchestrate pause/resume/stop, manage state transitions
- `download_state.rs`: Serialize/deserialize state, verify file integrity
- `downloader.rs` extensions: Add cancellation and resume to existing download logic
- `video_downloader.rs` extensions: Add pause/resume to video downloads

**Component Isolation**:

- Download control can be disabled without affecting basic download functionality
- Pause/resume failures gracefully fall back to re-download
- Each download has independent state (pausing one doesn't affect others)

**Service Layer Separation**:

- Data Access: `db.rs` functions for state persistence
- Business Logic: `download_controller.rs` orchestration
- Presentation: React components with control buttons

## Components and Interfaces

### Component 1: Download Controller (`download_controller.rs`)

**Purpose**: Orchestrate pause/stop/resume actions and manage download state transitions

**Public Interface**:

```rust
use anyhow::Result;
use tokio::sync::{mpsc, Mutex};
use std::sync::Arc;
use std::collections::HashMap;
use tokio_util::sync::CancellationToken;

/// Download controller managing all active downloads
pub struct DownloadController {
    /// Map of course_id to cancellation token
    active_downloads: Arc<Mutex<HashMap<i64, CancellationToken>>>,
    /// Database connection pool
    db_pool: sqlx::SqlitePool,
    /// Storage path for downloads
    storage_path: std::path::PathBuf,
}

impl DownloadController {
    pub fn new(db_pool: sqlx::SqlitePool, storage_path: std::path::PathBuf) -> Self

    /// Start a new download with control support
    pub async fn start_download(
        &self,
        course_id: i64,
        course_slug: &str,
        include_videos: bool,
    ) -> Result<()>

    /// Pause an active download
    pub async fn pause_download(&self, course_id: i64) -> Result<()>

    /// Resume a paused download
    pub async fn resume_download(&self, course_id: i64) -> Result<()>

    /// Stop a download permanently
    pub async fn stop_download(&self, course_id: i64, delete_files: bool) -> Result<()>

    /// Get current download state
    pub async fn get_download_state(&self, course_id: i64) -> Result<Option<DownloadState>>

    /// Get all active/paused downloads
    pub async fn get_all_download_states(&self) -> Result<Vec<DownloadState>>
}
```

**Dependencies**:

- `tokio::sync::CancellationToken` for cooperative cancellation
- `tokio::sync::Mutex` for thread-safe state management
- `download_state.rs` for state persistence
- `downloader.rs` for actual download execution
- `video_downloader.rs` for video downloads

**Implementation Details**:

**Pause Flow**:

```rust
pub async fn pause_download(&self, course_id: i64) -> Result<()> {
    // 1. Get cancellation token for this download
    let mut downloads = self.active_downloads.lock().await;
    let token = downloads.get(&course_id)
        .ok_or_else(|| anyhow::anyhow!("Download not active"))?;

    // 2. Trigger cancellation (cooperative - download will stop gracefully)
    token.cancel();

    // 3. Wait for download to finish current chunk (up to 5 seconds)
    tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;

    // 4. Get current progress from downloader
    let state = self.get_current_state(course_id).await?;

    // 5. Save state to database
    crate::download_state::save_download_state(&self.db_pool, course_id, &state).await?;

    // 6. Update course status
    crate::db::update_course_download_status(&self.db_pool, course_id, "paused").await?;

    // 7. Remove from active downloads
    downloads.remove(&course_id);

    Ok(())
}
```

**Resume Flow**:

```rust
pub async fn resume_download(&self, course_id: i64) -> Result<()> {
    // 1. Restore state from database
    let state = crate::download_state::restore_download_state(&self.db_pool, course_id).await?
        .ok_or_else(|| anyhow::anyhow!("No saved state found"))?;

    // 2. Verify existing files
    crate::download_state::verify_partial_files(&state).await?;

    // 3. Create new cancellation token
    let token = CancellationToken::new();
    self.active_downloads.lock().await.insert(course_id, token.clone());

    // 4. Resume download from saved position
    self.resume_download_from_state(course_id, state, token).await?;

    // 5. Update course status
    crate::db::update_course_download_status(&self.db_pool, course_id, "active").await?;

    Ok(())
}
```

---

### Component 2: Download State (`download_state.rs`)

**Purpose**: Persist and restore download state to/from database

**Public Interface**:

```rust
use anyhow::Result;
use serde::{Deserialize, Serialize};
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
    pub paused_at: Option<String>,  // RFC3339 timestamp
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum DownloadStatus {
    Queued,
    Active,
    Paused,
    Stopped,
    Completed,
    Failed,
}

/// Save download state to database
pub async fn save_download_state(
    pool: &sqlx::SqlitePool,
    course_id: i64,
    state: &DownloadState,
) -> Result<()>

/// Restore download state from database
pub async fn restore_download_state(
    pool: &sqlx::SqlitePool,
    course_id: i64,
) -> Result<Option<DownloadState>>

/// Delete download state (called after completion or stop)
pub async fn delete_download_state(
    pool: &sqlx::SqlitePool,
    course_id: i64,
) -> Result<()>

/// Verify that partial files exist and match expected size
pub async fn verify_partial_files(state: &DownloadState) -> Result<()>

/// Clean up partial files (called when user chooses delete on stop)
pub async fn cleanup_partial_files(state: &DownloadState) -> Result<()>
```

**Implementation Details**:

**State Serialization**:

```rust
pub async fn save_download_state(
    pool: &sqlx::SqlitePool,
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
```

**File Verification**:

```rust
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
```

---

### Component 3: Extended Downloader (`downloader.rs`)

**Purpose**: Add cancellation and resume support to existing download functions

**Extended Interface**:

```rust
use tokio_util::sync::CancellationToken;

/// Download a file with cancellation support and resume capability
pub async fn download_file_resumable(
    url: &str,
    destination: &Path,
    resume_from_byte: Option<u64>,
    cancellation_token: CancellationToken,
    progress_callback: Option<impl Fn(DownloadProgress)>,
) -> Result<()>

/// Download batch with cancellation
pub async fn download_batch_cancellable(
    urls: Vec<(String, String)>,
    max_concurrent: usize,
    cancellation_token: CancellationToken,
) -> Result<Vec<Result<()>>>
```

**Implementation Details**:

**HTTP Range Requests for Resume**:

```rust
pub async fn download_file_resumable(
    url: &str,
    destination: &Path,
    resume_from_byte: Option<u64>,
    cancellation_token: CancellationToken,
    progress_callback: Option<impl Fn(DownloadProgress)>,
) -> Result<()> {
    let client = reqwest::Client::new();

    // Build request with Range header if resuming
    let mut request = client.get(url);
    let mut downloaded = 0u64;

    if let Some(offset) = resume_from_byte {
        request = request.header("Range", format!("bytes={}-", offset));
        downloaded = offset;
    }

    let response = request.send().await?;

    // Check if server supports Range requests
    if resume_from_byte.is_some() && response.status() != 206 {
        // Server doesn't support resume, start from beginning
        return download_file_resumable(url, destination, None, cancellation_token, progress_callback).await;
    }

    let total_size = if let Some(offset) = resume_from_byte {
        // For Range requests, calculate total from Content-Range header
        response.content_length().map(|len| len + offset)
    } else {
        response.content_length()
    };

    // Open file in append mode if resuming, create if new
    let mut file = if resume_from_byte.is_some() {
        tokio::fs::OpenOptions::new()
            .append(true)
            .open(destination)
            .await?
    } else {
        // Create parent directory if needed
        if let Some(parent) = destination.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }
        File::create(destination).await?
    };

    let mut stream = response.bytes_stream();

    while let Some(chunk_result) = stream.next().await {
        // Check for cancellation
        if cancellation_token.is_cancelled() {
            return Err(anyhow::anyhow!("Download cancelled"));
        }

        let chunk = chunk_result?;
        file.write_all(&chunk).await?;

        downloaded += chunk.len() as u64;

        if let Some(ref callback) = progress_callback {
            let percentage = if let Some(total) = total_size {
                (downloaded as f64 / total as f64) * 100.0
            } else {
                0.0
            };

            callback(DownloadProgress {
                url: url.to_string(),
                downloaded_bytes: downloaded,
                total_bytes: total_size,
                percentage,
            });
        }
    }

    file.flush().await?;
    Ok(())
}
```

---

### Component 4: Extended Video Downloader (`video_downloader.rs`)

**Purpose**: Add pause/resume capabilities to video downloads

**Extended Interface**:

```rust
impl VideoDownloadManager {
    /// Download videos with cancellation support
    pub async fn download_videos_batch_cancellable(
        &self,
        videos: Vec<VideoInfo>,
        output_dir: &Path,
        max_concurrent: usize,
        cancellation_token: CancellationToken,
        progress_tx: mpsc::Sender<VideoDownloadProgress>,
    ) -> Result<Vec<VideoDownloadResult>>

    /// Get list of completed video IDs (for resume)
    pub async fn get_completed_videos(
        &self,
        output_dir: &Path,
    ) -> Result<Vec<String>>
}
```

**Implementation Details**:

- yt-dlp processes killed gracefully on pause via `child.kill().await`
- Completed videos tracked in database
- On resume, skip already-downloaded videos
- Partial video files deleted (yt-dlp doesn't support mid-file resume)

---

### Component 5: Database Extensions (`db.rs`)

**Purpose**: Add download_state table and update courses table with status

**Schema Extensions**:

```sql
-- New table for download state persistence
CREATE TABLE IF NOT EXISTS download_state (
    course_id INTEGER PRIMARY KEY,
    state_json TEXT NOT NULL,
    status TEXT NOT NULL CHECK (status IN ('queued', 'active', 'paused', 'stopped', 'completed', 'failed')),
    created_at TEXT DEFAULT CURRENT_TIMESTAMP,
    updated_at TEXT DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (course_id) REFERENCES courses(id) ON DELETE CASCADE
);

-- Add download_status column to courses table (migration)
ALTER TABLE courses ADD COLUMN download_status TEXT DEFAULT 'queued';
```

**Public Interface**:

```rust
/// Insert or update download state
pub async fn upsert_download_state(
    pool: &SqlitePool,
    course_id: i64,
    state_json: &str,
    status: &str,
) -> Result<()>

/// Get download state for a course
pub async fn get_download_state(
    pool: &SqlitePool,
    course_id: i64,
) -> Result<Option<(String, String)>>  // (state_json, status)

/// Delete download state
pub async fn delete_download_state(
    pool: &SqlitePool,
    course_id: i64,
) -> Result<()>

/// Update course download status
pub async fn update_course_download_status(
    pool: &SqlitePool,
    course_id: i64,
    status: &str,
) -> Result<()>

/// Get all courses with paused downloads
pub async fn get_paused_downloads(pool: &SqlitePool) -> Result<Vec<Course>>
```

---

### Component 6: Tauri Commands (`lib.rs` extensions)

**Purpose**: Expose download control to frontend

**Public Interface**:

```rust
#[tauri::command]
async fn pause_download(
    state: State<'_, AppState>,
    course_id: i64,
) -> Result<String, String>

#[tauri::command]
async fn resume_download(
    state: State<'_, AppState>,
    course_id: i64,
) -> Result<String, String>

#[tauri::command]
async fn stop_download(
    state: State<'_, AppState>,
    course_id: i64,
    delete_files: bool,
) -> Result<String, String>

#[tauri::command]
async fn get_download_states(
    state: State<'_, AppState>,
) -> Result<Vec<DownloadState>, String>
```

## Data Models

### DownloadState (Rust - `download_state.rs`)

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadState {
    pub course_id: i64,
    pub course_slug: String,
    pub status: DownloadStatus,

    // Progress tracking
    pub total_files: usize,
    pub completed_files: usize,
    pub completed_file_paths: Vec<String>,

    // Current file
    pub current_file_url: Option<String>,
    pub current_file_path: Option<String>,
    pub current_file_bytes_downloaded: u64,

    // Video state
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
pub enum DownloadStatus {
    Queued,
    Active,
    Paused,
    Stopped,
    Completed,
    Failed,
}
```

### DownloadState (TypeScript - `types.ts`)

```typescript
export interface DownloadState {
  course_id: number;
  course_slug: string;
  status: 'queued' | 'active' | 'paused' | 'stopped' | 'completed' | 'failed';

  total_files: number;
  completed_files: number;
  completed_file_paths: string[];

  current_file_url: string | null;
  current_file_path: string | null;
  current_file_bytes_downloaded: number;

  include_videos: boolean;
  total_videos: number;
  completed_videos: number;
  completed_video_ids: string[];

  paused_at: string | null;
  created_at: string;
  updated_at: string;
}
```

### Database Schema

**download_state table**:

| Column | Type | Description |
|--------|------|-------------|
| course_id | INTEGER PRIMARY KEY | Foreign key to courses table |
| state_json | TEXT NOT NULL | Serialized DownloadState JSON |
| status | TEXT NOT NULL | Current status (enum check) |
| created_at | TEXT | Timestamp when state was created |
| updated_at | TEXT | Timestamp of last update |

**courses table (migration)**:

Add column: `download_status TEXT DEFAULT 'queued'`

## Error Handling

### Error Scenarios

#### 1. Pause During Network Interruption

- **Detection**: Cancellation token triggered but network already dropped
- **Handling**:
  - Wait for current chunk to timeout naturally (5 seconds max)
  - Save whatever state is available
  - Mark as paused even if state is incomplete
- **User Impact**:
  - Pause succeeds
  - Resume will verify files and re-download any corrupted partials

#### 2. Resume with Missing Files

- **Detection**: Saved state references files that no longer exist
- **Handling**:
  - File verification detects missing files
  - Remove missing files from completed list
  - Resume will re-download missing files
- **User Impact**:
  - Warning: "Some files were deleted. Re-downloading X files."
  - Resume proceeds with re-download

#### 3. Resume with Server Not Supporting Range

- **Detection**: HTTP 200 instead of 206 Partial Content
- **Handling**:
  - Fall back to full file re-download
  - Update state to mark file as incomplete
- **User Impact**:
  - Warning: "Server doesn't support resume. Re-downloading current file."
  - Slight bandwidth waste, but download succeeds

#### 4. Stop with Partial Files

- **Detection**: User clicks stop, partial files exist on disk
- **Handling**:
  - Show dialog: "Delete partial files (free X MB) or Keep for later resume?"
  - If delete: Remove all files in course directory
  - If keep: Mark as stopped but retain files
- **User Impact**:
  - User decides whether to free space or keep progress

#### 5. Application Crash During Download

- **Detection**: On app restart, find course with `download_status = 'active'`
- **Handling**:
  - Auto-detect incomplete downloads
  - Show notification: "Found 3 interrupted downloads. Resume?"
  - User can choose to resume or stop each one
- **User Impact**:
  - Automatic recovery
  - No lost progress from crashes

#### 6. Multiple Pause Clicks

- **Detection**: User clicks pause multiple times rapidly
- **Handling**:
  - Check if already pausing/paused before starting new pause
  - Return error: "Download is already paused"
  - UI disables button during pause operation
- **User Impact**:
  - No duplicate state saves
  - Clear feedback

#### 7. Video Download Pause

- **Detection**: User pauses while yt-dlp is downloading video
- **Handling**:
  - Send kill signal to yt-dlp process
  - Wait up to 5 seconds for graceful termination
  - Delete partial video file (yt-dlp `.part` file)
  - Mark current video as incomplete in state
- **User Impact**:
  - Video will restart from beginning on resume (yt-dlp limitation)
  - Progress message: "Video 5/24 will restart on resume"

## Testing Strategy

### Unit Testing (Rust)

**File**: `download_state.rs`

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_save_and_restore_state() {
        let pool = setup_test_db().await;

        let state = DownloadState {
            course_id: 1,
            course_slug: "6-001".to_string(),
            status: DownloadStatus::Paused,
            total_files: 10,
            completed_files: 5,
            completed_file_paths: vec!["file1.pdf".to_string()],
            // ... other fields
        };

        save_download_state(&pool, 1, &state).await.unwrap();

        let restored = restore_download_state(&pool, 1).await.unwrap().unwrap();
        assert_eq!(restored.course_id, 1);
        assert_eq!(restored.status, DownloadStatus::Paused);
        assert_eq!(restored.completed_files, 5);
    }

    #[tokio::test]
    async fn test_verify_partial_files_missing() {
        let state = DownloadState {
            completed_file_paths: vec!["/nonexistent/file.pdf".to_string()],
            // ... other fields
        };

        let result = verify_partial_files(&state).await;
        assert!(result.is_err());
    }
}
```

**File**: `download_controller.rs`

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_pause_and_resume() {
        let pool = setup_test_db().await;
        let storage = PathBuf::from("/tmp/test");
        let controller = DownloadController::new(pool, storage);

        // Start download
        controller.start_download(1, "6-001", false).await.unwrap();

        // Pause
        controller.pause_download(1).await.unwrap();

        // Verify state saved
        let state = controller.get_download_state(1).await.unwrap().unwrap();
        assert_eq!(state.status, DownloadStatus::Paused);

        // Resume
        controller.resume_download(1).await.unwrap();

        // Verify state restored
        let state = controller.get_download_state(1).await.unwrap().unwrap();
        assert_eq!(state.status, DownloadStatus::Active);
    }
}
```

### Integration Testing

**Scenario 1**: Full pause/resume cycle

```rust
#[tokio::test]
#[ignore] // Requires network
async fn test_full_pause_resume_cycle() {
    // 1. Start downloading a real course
    // 2. Wait for 50% progress
    // 3. Pause download
    // 4. Verify files exist on disk
    // 5. Verify state saved to DB
    // 6. Resume download
    // 7. Verify download completes without re-downloading completed files
    // 8. Verify final state is "completed"
}
```

**Scenario 2**: Stop with file cleanup

```rust
#[tokio::test]
async fn test_stop_with_delete() {
    // 1. Start download
    // 2. Wait for some files to download
    // 3. Stop with delete_files = true
    // 4. Verify all files deleted from disk
    // 5. Verify state removed from DB
}
```

### End-to-End Testing

**User Scenario 1**: Pause and resume across app restart

1. Start app
2. Download large course
3. Pause after 30% complete
4. Close app
5. Restart app
6. Verify paused download shown in UI
7. Click resume
8. Verify download continues from 30%

**User Scenario 2**: Multiple concurrent downloads with pause

1. Start downloading 3 courses
2. Pause course #2
3. Verify courses #1 and #3 continue
4. Resume course #2
5. Verify all 3 complete successfully

## Performance Optimizations

### 1. Lazy State Persistence

**Problem**: Saving state every progress update is expensive

**Solution**: Batch state updates

```rust
// Save state every 10% progress change or 30 seconds
if progress_change >= 10.0 || time_since_last_save >= 30.0 {
    save_download_state(&pool, course_id, &state).await?;
}
```

**Benefit**: Reduces database writes by 90%

### 2. Cancellation Check Frequency

**Problem**: Checking cancellation token on every byte wastes CPU

**Solution**: Check every chunk (not every byte)

```rust
while let Some(chunk_result) = stream.next().await {
    if cancellation_token.is_cancelled() {
        break;
    }
    // ... process chunk
}
```

**Benefit**: Negligible CPU overhead

### 3. File Verification Parallelism

**Problem**: Verifying 100 files sequentially is slow

**Solution**: Parallel verification with `futures::stream`

```rust
let verification_results = futures::stream::iter(files)
    .map(|file| async move { verify_file(&file).await })
    .buffer_unordered(10)
    .collect::<Vec<_>>()
    .await;
```

**Benefit**: 10x faster verification on resume

### 4. State JSON Compression

**Problem**: Large download states (1000s of files) bloat database

**Solution**: Compress state JSON with gzip before storing

```rust
use flate2::write::GzEncoder;
let compressed = compress_json(&state)?;
```

**Benefit**: 70% size reduction for large states

## Security Considerations

### 1. Path Traversal in Resume

**Risk**: Malicious state JSON with `../../` in file paths

**Mitigation**:

```rust
fn validate_file_path(path: &str, storage_root: &Path) -> Result<()> {
    let canonical = Path::new(path).canonicalize()?;
    if !canonical.starts_with(storage_root) {
        return Err(anyhow::anyhow!("Path traversal detected"));
    }
    Ok(())
}
```

### 2. State JSON Injection

**Risk**: Malicious JSON in database corrupts deserialization

**Mitigation**:

- Use serde's strict deserialization
- Validate all fields after deserialization
- Catch and log deserialization errors

### 3. Cancellation Token Leaks

**Risk**: Orphaned cancellation tokens consume memory

**Mitigation**:

- Always remove token from HashMap after download finishes
- Implement Drop trait to auto-cleanup
- Use weak references where possible

## Deployment Considerations

### Database Migration

**Migration**: Add `download_state` table and `courses.download_status` column

```sql
-- Migration v3
ALTER TABLE courses ADD COLUMN download_status TEXT DEFAULT 'queued';

CREATE TABLE IF NOT EXISTS download_state (
    course_id INTEGER PRIMARY KEY,
    state_json TEXT NOT NULL,
    status TEXT NOT NULL,
    created_at TEXT DEFAULT CURRENT_TIMESTAMP,
    updated_at TEXT DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (course_id) REFERENCES courses(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_download_state_status ON download_state(status);
```

### Backward Compatibility

- Existing downloads without state continue to work
- New pause/resume features are opt-in
- Fallback to re-download if resume fails

### Cross-Platform

- CancellationToken works on all platforms
- HTTP Range requests supported by MIT OCW CDN
- File path handling uses `std::path` for cross-platform compatibility

## Future Enhancements

1. **Smart Resume**: Detect network quality and auto-pause/resume
2. **Bandwidth Limits**: Throttle download speed during pause/resume
3. **Download Scheduler**: Schedule resume for off-peak hours
4. **Cloud State Sync**: Sync download state across devices
5. **Selective Resume**: Choose which files to resume
6. **Progressive Resume**: Resume highest-priority files first
7. **Mirror Fallback**: Attempt resume from alternative CDN
8. **Download Analytics**: Track pause/resume patterns for UX insights
