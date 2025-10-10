# Tasks: Download Pause/Stop/Resume Control

## Overview

Implementation tasks for the download pause/stop/resume control feature. Tasks are ordered for logical implementation flow and dependencies. Each task is atomic and focused on 1-3 files to maintain clear responsibility boundaries.

---

## Task 1: Database Migration - Add download_state Table

**Status**: `[ ]`

**Files**:
- `apps/ocw-offline/src-tauri/src/db.rs` (modify existing - add migration function)

**Description**:
Create database migration to add the `download_state` table and `download_status` column to the `courses` table. This provides persistence for download state across app sessions.

**Changes**:
1. Add new migration function `migrate_db_v3()`
2. Create `download_state` table with schema
3. Add `download_status` column to `courses` table
4. Create index on `download_state.status` for query performance

**Acceptance Criteria**:
- [ ] `download_state` table created with correct schema (course_id PK, state_json, status, timestamps)
- [ ] `courses.download_status` column added with default value 'queued'
- [ ] Index created on `download_state.status`
- [ ] Migration is idempotent (can run multiple times safely)
- [ ] Foreign key constraint enforces referential integrity

**Priority**: P0 (Critical)

**Requirements Implemented**: REQ-4

---

**_Prompt**:
```
Implement the task for spec download-control. First read the spec workflow guide, then implement the task:

Role: You are a database engineer specializing in SQLite schema design and migrations.

Task: Create database migration v3 to add download_state table and download_status column following requirement REQ-4 (Download State Persistence).

Context:
- Read `design.md` section "Component 5: Database Extensions"
- Existing migrations in `db.rs` at lines 177-213 (migrate_db_v2)
- Must extend existing `init_db()` and add new migration function
- Download state will be serialized as JSON and stored in state_json column

Changes Required:
1. Add to `apps/ocw-offline/src-tauri/src/db.rs`:

2. Create migration function after `migrate_db_v2`:
   ```rust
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
   ```

3. Call migration in `init_db()` after table creation (after line 99):
   ```rust
   migrate_db_v3(&pool).await?;
   ```

Restrictions:
- Do NOT modify existing tables except adding download_status column
- Use `.ok()` for ALTER TABLE to handle existing column gracefully
- Must use CHECK constraint for status enum validation
- Foreign key must cascade delete to clean up state when course deleted

_Leverage:
- Existing migration pattern from `migrate_db_v2()` at db.rs:177-213
- Index creation pattern from `init_db()` at db.rs:118-132

_Requirements: REQ-4 (Download State Persistence)

Success Criteria:
- Migration function compiles without errors
- All SQL statements are valid SQLite syntax
- Migration can run multiple times without errors
- Foreign key constraint works correctly
- Status CHECK constraint validates enum values

Instructions:
1. Edit `.spec-workflow/specs/download-control/tasks.md`
2. Change this task status from `[ ]` to `[-]`
3. Add migration function to db.rs
4. Call migration in init_db()
5. Test with `cargo build` in src-tauri directory
6. Change task status from `[-]` to `[x]`
```

---

## Task 2: Create Download State Module

**Status**: `[ ]`

**Files**:
- `apps/ocw-offline/src-tauri/src/download_state.rs` (new file)

**Description**:
Create module for download state serialization, persistence, and restoration. This module handles converting download state to/from JSON and verifying partial files.

**Changes**:
1. Create new file `download_state.rs`
2. Define `DownloadState` struct with all necessary fields
3. Define `DownloadStatus` enum
4. Implement `save_download_state()` function
5. Implement `restore_download_state()` function
6. Implement `delete_download_state()` function
7. Implement `verify_partial_files()` function
8. Implement `cleanup_partial_files()` function

**Acceptance Criteria**:
- [ ] `DownloadState` struct includes all progress tracking fields
- [ ] `DownloadStatus` enum matches database CHECK constraint values
- [ ] State serialization uses `serde_json` for JSON conversion
- [ ] File verification checks existence and non-zero size
- [ ] All functions use proper error handling with `anyhow::Result`

**Priority**: P0 (Critical)

**Requirements Implemented**: REQ-4, REQ-7

---

**_Prompt**:
```
Implement the task for spec download-control. First read the spec workflow guide, then implement the task:

Role: You are a Rust systems engineer specializing in state management and data persistence.

Task: Create download_state.rs module for state serialization and file verification following requirements REQ-4 and REQ-7.

Context:
- Read `design.md` sections "Component 2: Download State" and "Data Models"
- State will be serialized as JSON and stored in database
- File verification ensures existing files are valid before resume
- Must support both course materials and video downloads

Changes Required:
1. Create `apps/ocw-offline/src-tauri/src/download_state.rs`:

2. Add imports and structs:
   ```rust
   use anyhow::Result;
   use serde::{Deserialize, Serialize};
   use sqlx::SqlitePool;
   use std::path::PathBuf;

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
   ```

3. Implement state persistence functions (see design.md for full implementations):
   - `pub async fn save_download_state(pool: &SqlitePool, course_id: i64, state: &DownloadState) -> Result<()>`
   - `pub async fn restore_download_state(pool: &SqlitePool, course_id: i64) -> Result<Option<DownloadState>>`
   - `pub async fn delete_download_state(pool: &SqlitePool, course_id: i64) -> Result<()>`

4. Implement file verification:
   - `pub async fn verify_partial_files(state: &DownloadState) -> Result<()>`
   - `pub async fn cleanup_partial_files(state: &DownloadState) -> Result<()>`

Restrictions:
- Use `serde_json` for JSON serialization
- All functions must be async with proper error handling
- File paths must be validated to prevent path traversal
- Use `anyhow::Result` for error types

_Leverage:
- Existing database patterns from `db.rs`
- `serde::Serialize` and `serde::Deserialize` traits
- `tokio::fs` for async file operations
- `sqlx::query` for database operations

_Requirements: REQ-4 (State Persistence), REQ-7 (Resume and Error Handling)

Success Criteria:
- Module compiles without errors
- State can be serialized to JSON and back
- File verification detects missing/corrupted files
- Database operations use proper transactions
- All functions handle errors gracefully

Instructions:
1. Edit `.spec-workflow/specs/download-control/tasks.md`
2. Change this task status from `[ ]` to `[-]`
3. Create download_state.rs with all required code
4. Test with `cargo check` in src-tauri directory
5. Change task status from `[-]` to `[x]`
```

---

## Task 3: Extend Database Module with State Functions

**Status**: `[ ]`

**Files**:
- `apps/ocw-offline/src-tauri/src/db.rs` (modify existing)

**Description**:
Add database functions for download state CRUD operations. These functions interact with the download_state table created in Task 1.

**Changes**:
1. Add `upsert_download_state()` function
2. Add `get_download_state()` function
3. Add `delete_download_state()` function
4. Add `update_course_download_status()` function
5. Add `get_paused_downloads()` function

**Acceptance Criteria**:
- [ ] All functions use proper SQL with parameter binding
- [ ] Upsert uses `ON CONFLICT` to handle duplicates
- [ ] Functions return `Result` with proper error types
- [ ] Query functions return `Option` when record may not exist
- [ ] All functions follow existing db.rs patterns

**Priority**: P0 (Critical)

**Requirements Implemented**: REQ-4

---

**_Prompt**:
```
Implement the task for spec download-control. First read the spec workflow guide, then implement the task:

Role: You are a Rust database engineer specializing in sqlx and SQLite.

Task: Add download state database functions to db.rs following requirement REQ-4.

Context:
- Read `design.md` section "Component 5: Database Extensions"
- New `download_state` table created in Task 1
- Must follow existing db.rs function patterns
- State is stored as JSON string in state_json column

Changes Required:
1. Add to `apps/ocw-offline/src-tauri/src/db.rs` (after video functions at line 386):

2. Add download state functions:
   ```rust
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
   ```

Restrictions:
- Do NOT create new tables (already created in Task 1)
- Use parameter binding for all SQL queries
- Follow existing function naming and error handling patterns
- Use `chrono::Utc::now().to_rfc3339()` for timestamps

_Leverage:
- Existing database function patterns from `db.rs`
- Upsert pattern from `upsert_courses()` at db.rs:216-253
- Query pattern from `get_course_videos()` at db.rs:354-366
- `anyhow::Result` for error handling

_Requirements: REQ-4 (Download State Persistence)

Success Criteria:
- All 5 functions compile without errors
- Upsert correctly handles both insert and update
- Optional result handling is correct
- Functions follow existing code style
- SQL queries are valid SQLite syntax

Instructions:
1. Edit `.spec-workflow/specs/download-control/tasks.md`
2. Change this task status from `[ ]` to `[-]`
3. Add all 5 functions to db.rs
4. Test with `cargo check` in src-tauri directory
5. Change task status from `[-]` to `[x]`
```

---

## Task 4: Extend Downloader with Cancellation and Resume

**Status**: `[ ]`

**Files**:
- `apps/ocw-offline/src-tauri/src/downloader.rs` (modify existing)

**Description**:
Add cancellation token support and HTTP Range request resume capability to existing download functions.

**Changes**:
1. Add `tokio_util` dependency to Cargo.toml (for CancellationToken)
2. Create `download_file_resumable()` function with cancellation support
3. Create `download_batch_cancellable()` function
4. Add HTTP Range request header for resume from byte offset

**Acceptance Criteria**:
- [ ] Cancellation token checked during download loop
- [ ] HTTP Range requests sent with correct `bytes=X-` header
- [ ] Server 206 Partial Content response handled correctly
- [ ] Fallback to full download if server doesn't support Range
- [ ] File opened in append mode when resuming

**Priority**: P0 (Critical)

**Requirements Implemented**: REQ-1, REQ-2, REQ-8

---

**_Prompt**:
```
Implement the task for spec download-control. First read the spec workflow guide, then implement the task:

Role: You are a Rust network engineer specializing in HTTP and async I/O.

Task: Extend downloader.rs with cancellation and resume support following requirements REQ-1, REQ-2, and REQ-8.

Context:
- Read `design.md` section "Component 3: Extended Downloader"
- Existing `download_file()` at downloader.rs:16-59
- Must add CancellationToken support for cooperative cancellation
- HTTP Range requests allow resuming from byte offset

Changes Required:
1. Add to `apps/ocw-offline/src-tauri/Cargo.toml` dependencies:
   ```toml
   tokio-util = { version = "0.7", features = ["sync"] }
   ```

2. Add to `apps/ocw-offline/src-tauri/src/downloader.rs` (after existing functions):

3. Add import at top:
   ```rust
   use tokio_util::sync::CancellationToken;
   ```

4. Add resumable download function:
   ```rust
   /// Download file with cancellation and resume support
   pub async fn download_file_resumable(
       url: &str,
       destination: &Path,
       resume_from_byte: Option<u64>,
       cancellation_token: CancellationToken,
       progress_callback: Option<impl Fn(DownloadProgress)>,
   ) -> Result<()> {
       let client = reqwest::Client::new();
       let mut request = client.get(url);
       let mut downloaded = 0u64;

       // Add Range header if resuming
       if let Some(offset) = resume_from_byte {
           request = request.header("Range", format!("bytes={}-", offset));
           downloaded = offset;
       }

       let response = request.send().await?;

       // Check if server supports resume (206 Partial Content)
       if resume_from_byte.is_some() && response.status() != 206 {
           // Server doesn't support Range, restart from beginning
           return download_file_resumable(url, destination, None, cancellation_token, progress_callback).await;
       }

       let total_size = if let Some(offset) = resume_from_byte {
           response.content_length().map(|len| len + offset)
       } else {
           response.content_length()
       };

       // Open file in append or create mode
       let mut file = if resume_from_byte.is_some() {
           tokio::fs::OpenOptions::new()
               .append(true)
               .open(destination)
               .await?
       } else {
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

   /// Download batch with cancellation
   pub async fn download_batch_cancellable(
       urls: Vec<(String, String, Option<u64>)>, // (url, dest, resume_from)
       max_concurrent: usize,
       cancellation_token: CancellationToken,
   ) -> Result<Vec<Result<()>>> {
       let token = cancellation_token.clone();

       let tasks = urls.into_iter().map(|(url, dest, resume_from)| {
           let token = token.clone();
           tokio::spawn(async move {
               download_file_resumable(&url, Path::new(&dest), resume_from, token, None::<fn(DownloadProgress)>).await
           })
       });

       let results = futures::stream::iter(tasks)
           .buffer_unordered(max_concurrent)
           .collect::<Vec<_>>()
           .await;

       Ok(results.into_iter().map(|r| r.unwrap()).collect())
   }
   ```

Restrictions:
- Do NOT modify existing `download_file()` function
- Must check cancellation token in download loop
- Use `reqwest::header` for HTTP headers
- Handle both 200 and 206 response codes correctly

_Leverage:
- Existing `download_file()` function as reference
- `tokio::fs::OpenOptions` for append mode
- `futures::StreamExt` for stream processing
- Existing `DownloadProgress` struct

_Requirements: REQ-1 (Pause Downloads), REQ-2 (Resume Downloads), REQ-8 (Network Handling)

Success Criteria:
- Functions compile without errors
- Cancellation token stops download gracefully
- HTTP Range requests work with supporting servers
- Fallback to full download works correctly
- File append mode works for resume

Instructions:
1. Edit `.spec-workflow/specs/download-control/tasks.md`
2. Change this task status from `[ ]` to `[-]`
3. Add tokio-util to Cargo.toml
4. Add functions to downloader.rs
5. Test with `cargo build` in src-tauri directory
6. Change task status from `[-]` to `[x]`
```

---

## Task 5: Create Download Controller Module

**Status**: `[ ]`

**Files**:
- `apps/ocw-offline/src-tauri/src/download_controller.rs` (new file)

**Description**:
Create the main download controller that orchestrates pause/stop/resume actions and manages download state transitions.

**Changes**:
1. Create new file `download_controller.rs`
2. Define `DownloadController` struct with active downloads map
3. Implement `start_download()` method
4. Implement `pause_download()` method
5. Implement `resume_download()` method
6. Implement `stop_download()` method
7. Implement state getters

**Acceptance Criteria**:
- [ ] Controller manages HashMap of active downloads with cancellation tokens
- [ ] Pause method saves state before returning
- [ ] Resume method restores state and continues download
- [ ] Stop method optionally deletes files
- [ ] All methods are thread-safe with proper locking

**Priority**: P0 (Critical)

**Requirements Implemented**: REQ-1, REQ-2, REQ-3, REQ-9

---

**_Prompt**:
```
Implement the task for spec download-control. First read the spec workflow guide, then implement the task:

Role: You are a Rust systems architect specializing in async state management and orchestration.

Task: Create download_controller.rs to orchestrate pause/stop/resume operations following requirements REQ-1, REQ-2, REQ-3, and REQ-9.

Context:
- Read `design.md` section "Component 1: Download Controller"
- Controller manages active downloads with cancellation tokens
- Uses download_state.rs for persistence
- Uses extended downloader.rs for actual downloads
- Must be thread-safe for concurrent access

Changes Required:
1. Create `apps/ocw-offline/src-tauri/src/download_controller.rs`:

2. See design.md "Component 1: Download Controller" for full implementation including:
   - `pub struct DownloadController` with active_downloads HashMap
   - `pub fn new(db_pool, storage_path)` constructor
   - `pub async fn start_download(course_id, course_slug, include_videos)`
   - `pub async fn pause_download(course_id)`
   - `pub async fn resume_download(course_id)`
   - `pub async fn stop_download(course_id, delete_files)`
   - `pub async fn get_download_state(course_id)`
   - `pub async fn get_all_download_states()`

3. Key implementation points:
   - Use `Arc<Mutex<HashMap<i64, CancellationToken>>>` for thread-safe token management
   - Pause: trigger cancellation, wait, save state
   - Resume: restore state, verify files, create new token, continue download
   - Stop: cancel download, optionally delete files, remove state

Restrictions:
- Must use `tokio::sync::Mutex` for async-safe locking
- All methods must be async
- Errors must be propagated with `anyhow::Result`
- Must not leak cancellation tokens (remove from map after finish)

_Leverage:
- `download_state.rs` functions for persistence
- `downloader.rs::download_file_resumable` for downloads
- `tokio_util::sync::CancellationToken` for cancellation
- `std::collections::HashMap` for token storage

_Requirements: REQ-1 (Pause), REQ-2 (Resume), REQ-3 (Stop), REQ-9 (Multiple Downloads)

Success Criteria:
- Module compiles without errors
- Controller is thread-safe
- Pause/resume/stop work correctly
- State is properly persisted
- No memory leaks (tokens cleaned up)

Instructions:
1. Edit `.spec-workflow/specs/download-control/tasks.md`
2. Change this task status from `[ ]` to `[-]`
3. Create download_controller.rs with full implementation
4. Test with `cargo check` in src-tauri directory
5. Change task status from `[-]` to `[x]`
```

---

## Task 6: Extend Video Downloader with Cancellation

**Status**: `[ ]`

**Files**:
- `apps/ocw-offline/src-tauri/src/video_downloader.rs` (modify existing)

**Description**:
Add cancellation support to video downloads. Since rustube/yt-dlp doesn't support mid-file resume, handle cancellation by killing process and marking video as incomplete.

**Changes**:
1. Add cancellation token parameter to download methods
2. Check cancellation before starting each video
3. Handle process termination gracefully
4. Add method to get completed videos for resume

**Acceptance Criteria**:
- [ ] Cancellation token checked before each video download
- [ ] Incomplete videos are not marked as complete
- [ ] Batch download respects cancellation
- [ ] Completed video list can be retrieved for resume

**Priority**: P1 (High)

**Requirements Implemented**: REQ-7

---

**_Prompt**:
```
Implement the task for spec download-control. First read the spec workflow guide, then implement the task:

Role: You are a Rust developer specializing in process management and async operations.

Task: Extend video_downloader.rs with cancellation support following requirement REQ-7.

Context:
- Read `design.md` section "Component 4: Extended Video Downloader"
- Existing video_downloader.rs from course-video-download spec
- rustube doesn't support mid-video resume, must restart incomplete videos
- Track completed videos to skip on resume

Changes Required:
1. Modify `apps/ocw-offline/src-tauri/src/video_downloader.rs`:

2. Add cancellation token parameter to download_video:
   ```rust
   pub async fn download_video(
       &self,
       video_info: &VideoInfo,
       output_dir: &Path,
       progress_tx: mpsc::Sender<VideoDownloadProgress>,
       current_video: usize,
       total_videos: usize,
       cancellation_token: tokio_util::sync::CancellationToken,
   ) -> Result<VideoDownloadResult>
   ```

3. Check cancellation before starting download:
   ```rust
   if cancellation_token.is_cancelled() {
       return Err(anyhow::anyhow!("Download cancelled"));
   }
   ```

4. Add to download_videos_batch:
   ```rust
   pub async fn download_videos_batch_cancellable(
       &self,
       videos: Vec<VideoInfo>,
       output_dir: &Path,
       max_concurrent: usize,
       cancellation_token: CancellationToken,
       progress_tx: mpsc::Sender<VideoDownloadProgress>,
   ) -> Result<Vec<VideoDownloadResult>>
   ```

5. Add helper to get completed videos:
   ```rust
   pub async fn get_completed_videos(
       &self,
       output_dir: &Path,
   ) -> Result<Vec<String>> {
       let mut completed = Vec::new();
       let mut entries = tokio::fs::read_dir(output_dir).await?;

       while let Some(entry) = entries.next_entry().await? {
           if entry.path().extension().and_then(|s| s.to_str()) == Some("mp4") {
               if let Some(filename) = entry.file_name().to_str() {
                   // Extract video ID from filename
                   completed.push(filename.to_string());
               }
           }
       }

       Ok(completed)
   }
   ```

Restrictions:
- Do NOT break existing video download functionality
- Must check cancellation before each video, not during
- Delete partial .part files on cancellation
- Track completed videos for resume

_Leverage:
- Existing `VideoDownloadManager` structure
- `tokio_util::sync::CancellationToken` from downloader task
- `tokio::fs` for file operations

_Requirements: REQ-7 (Video Download Control Integration)

Success Criteria:
- Cancellation works correctly
- Completed videos can be retrieved
- Partial downloads are cleaned up
- Resume skips completed videos

Instructions:
1. Edit `.spec-workflow/specs/download-control/tasks.md`
2. Change this task status from `[ ]` to `[-]`
3. Modify video_downloader.rs
4. Test with `cargo check` in src-tauri directory
5. Change task status from `[-]` to `[x]`
```

---

## Task 7: Add Tauri Commands for Download Control

**Status**: `[ ]`

**Files**:
- `apps/ocw-offline/src-tauri/src/lib.rs` (modify existing)
- `apps/ocw-offline/src-tauri/src/download_controller.rs` (import)
- `apps/ocw-offline/src-tauri/src/download_state.rs` (import)

**Description**:
Add Tauri commands to expose download control functionality to the frontend. Create command handlers for pause, resume, stop, and status queries.

**Changes**:
1. Add module declarations for download_controller and download_state
2. Implement `pause_download` command
3. Implement `resume_download` command
4. Implement `stop_download` command
5. Implement `get_download_states` command
6. Register all commands in invoke_handler

**Acceptance Criteria**:
- [ ] All 4 commands registered in invoke_handler
- [ ] Commands properly access AppState for db_pool and storage_path
- [ ] Error handling follows existing pattern: `Result<T, String>`
- [ ] Commands create/access shared DownloadController instance

**Priority**: P0 (Critical)

**Requirements Implemented**: REQ-5, REQ-6

---

**_Prompt**:
```
Implement the task for spec download-control. First read the spec workflow guide, then implement the task:

Role: You are a Tauri backend engineer expert in IPC and Rust integration.

Task: Add 4 new Tauri commands for download control following requirements REQ-5 and REQ-6.

Context:
- Read `design.md` section "Component 6: Tauri Commands"
- Existing commands in lib.rs
- Must integrate with DownloadController
- AppState provides db_pool and storage_path

Changes Required:
1. Add module declarations in `apps/ocw-offline/src-tauri/src/lib.rs` (after existing mods):
   ```rust
   mod download_state;
   mod download_controller;
   ```

2. Add to AppState (if not already present):
   ```rust
   download_controller: Arc<Mutex<Option<DownloadController>>>,
   ```

3. Initialize in tauri::Builder (in run() function):
   ```rust
   let controller = DownloadController::new(
       db_pool.clone(),
       storage_path.clone()
   );
   ```

4. Add 4 commands:
   ```rust
   #[tauri::command]
   async fn pause_download(
       state: State<'_, AppState>,
       course_id: i64,
   ) -> Result<String, String> {
       let controller_guard = state.download_controller.lock().await;
       let controller = controller_guard.as_ref()
           .ok_or("Download controller not initialized")?;

       controller.pause_download(course_id).await
           .map_err(|e| e.to_string())?;

       Ok("Download paused successfully".to_string())
   }

   #[tauri::command]
   async fn resume_download(
       state: State<'_, AppState>,
       course_id: i64,
   ) -> Result<String, String> {
       let controller_guard = state.download_controller.lock().await;
       let controller = controller_guard.as_ref()
           .ok_or("Download controller not initialized")?;

       controller.resume_download(course_id).await
           .map_err(|e| e.to_string())?;

       Ok("Download resumed successfully".to_string())
   }

   #[tauri::command]
   async fn stop_download(
       state: State<'_, AppState>,
       course_id: i64,
       delete_files: bool,
   ) -> Result<String, String> {
       let controller_guard = state.download_controller.lock().await;
       let controller = controller_guard.as_ref()
           .ok_or("Download controller not initialized")?;

       controller.stop_download(course_id, delete_files).await
           .map_err(|e| e.to_string())?;

       Ok("Download stopped successfully".to_string())
   }

   #[tauri::command]
   async fn get_download_states(
       state: State<'_, AppState>,
   ) -> Result<Vec<download_state::DownloadState>, String> {
       let controller_guard = state.download_controller.lock().await;
       let controller = controller_guard.as_ref()
           .ok_or("Download controller not initialized")?;

       let states = controller.get_all_download_states().await
           .map_err(|e| e.to_string())?;

       Ok(states)
   }
   ```

5. Register in invoke_handler:
   ```rust
   .invoke_handler(tauri::generate_handler![
       // ... existing commands
       pause_download,
       resume_download,
       stop_download,
       get_download_states,
   ])
   ```

Restrictions:
- Do NOT modify existing commands
- Follow error handling pattern: `.map_err(|e| e.to_string())`
- Use State<'_, AppState> for all commands
- Properly lock and access controller

_Leverage:
- Existing command patterns in lib.rs
- AppState access pattern
- Error handling conventions
- `download_controller` module

_Requirements: REQ-5 (Download Control UI), REQ-6 (Progress Tracking)

Success Criteria:
- All 4 commands compile without errors
- Commands properly access DownloadController
- Error messages are user-friendly
- invoke_handler includes all commands

Instructions:
1. Edit `.spec-workflow/specs/download-control/tasks.md`
2. Change this task status from `[ ]` to `[-]`
3. Add module declarations and commands
4. Register in invoke_handler
5. Test with `cargo build` in src-tauri directory
6. Change task status from `[-]` to `[x]`
```

---

## Task 8: Add TypeScript Types for Download State

**Status**: `[ ]`

**Files**:
- `apps/ocw-offline/src/types.ts` (modify existing)

**Description**:
Add TypeScript interfaces for download state to enable type-safe frontend-backend communication.

**Changes**:
1. Add `DownloadState` interface
2. Add `DownloadStatus` type union
3. Ensure field names match Rust serialization (snake_case)

**Acceptance Criteria**:
- [ ] `DownloadState` interface matches Rust struct fields
- [ ] `DownloadStatus` type union matches Rust enum
- [ ] Field names use snake_case (matches serde default)
- [ ] TypeScript compiles without errors

**Priority**: P1 (High)

**Requirements Implemented**: NFR-5

---

**_Prompt**:
```
Implement the task for spec download-control. First read the spec workflow guide, then implement the task:

Role: You are a TypeScript developer specializing in type systems and Rust-TypeScript integration.

Task: Add TypeScript interfaces for download state following requirement NFR-5 (Usability).

Context:
- Read `design.md` section "Data Models"
- Types must match Rust serialization exactly
- serde uses snake_case by default
- Fields must align with DownloadState struct

Changes Required:
1. Add to `apps/ocw-offline/src/types.ts` (at end of file):

```typescript
export interface DownloadState {
  course_id: number;
  course_slug: string;
  status: DownloadStatus;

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

export type DownloadStatus =
  | 'queued'
  | 'active'
  | 'paused'
  | 'stopped'
  | 'completed'
  | 'failed';
```

Restrictions:
- Do NOT modify existing interfaces
- Use snake_case for field names (matches Rust serde)
- Use number for all numeric types
- Use null instead of undefined for optional fields

_Leverage:
- Existing types.ts structure
- Other interface examples in the file

_Requirements: NFR-5 (Usability - Clear Feedback)

Success Criteria:
- Interfaces compile without TypeScript errors
- Field names match Rust exactly
- Types are exported for use in components
- Follows existing types.ts patterns

Instructions:
1. Edit `.spec-workflow/specs/download-control/tasks.md`
2. Change this task status from `[ ]` to `[-]`
3. Add interfaces to types.ts
4. Run `npm run build` to check for errors
5. Change task status from `[-]` to `[x]`
```

---

## Task 9: Add Download Control UI Components

**Status**: `[ ]`

**Files**:
- `apps/ocw-offline/src/components/CourseBrowser.tsx` (modify existing)

**Description**:
Integrate download control UI into existing course browser. Add pause/stop/resume buttons and status display.

**Changes**:
1. Import download state types
2. Add state management for download status
3. Add pause/resume/stop buttons to download UI
4. Add confirmation dialog for stop action
5. Display paused status and time

**Acceptance Criteria**:
- [ ] Pause button appears during active downloads
- [ ] Resume button appears for paused downloads
- [ ] Stop button shows confirmation dialog
- [ ] Paused status displays "Paused X hours ago"
- [ ] Buttons disable during action execution

**Priority**: P2 (Medium)

**Requirements Implemented**: REQ-5, REQ-6

---

**_Prompt**:
```
Implement the task for spec download-control. First read the spec workflow guide, then implement the task:

Role: You are a React frontend engineer specializing in UI integration and state management.

Task: Integrate download control UI into CourseBrowser following requirements REQ-5 and REQ-6.

Context:
- Read `design.md` for UI integration
- Existing CourseBrowser component
- Use Tauri invoke() for backend commands
- Show pause/resume/stop buttons based on download status

Changes Required:
1. Modify `apps/ocw-offline/src/components/CourseBrowser.tsx`:

2. Add imports:
   ```typescript
   import { DownloadState, DownloadStatus } from '../types';
   import { invoke } from '@tauri-apps/api/core';
   ```

3. Add state:
   ```typescript
   const [downloadState, setDownloadState] = useState<DownloadState | null>(null);
   const [isActionInProgress, setIsActionInProgress] = useState(false);
   ```

4. Add control button handlers:
   ```typescript
   const handlePause = async (courseId: number) => {
       setIsActionInProgress(true);
       try {
           await invoke('pause_download', { courseId });
           // Refresh download state
       } catch (error) {
           console.error('Pause failed:', error);
       } finally {
           setIsActionInProgress(false);
       }
   };

   const handleResume = async (courseId: number) => {
       setIsActionInProgress(true);
       try {
           await invoke('resume_download', { courseId });
       } catch (error) {
           console.error('Resume failed:', error);
       } finally {
           setIsActionInProgress(false);
       }
   };

   const handleStop = async (courseId: number, deleteFiles: boolean) => {
       const confirmed = window.confirm(
           deleteFiles
               ? 'Stop download and delete all files?'
               : 'Stop download but keep files?'
       );

       if (!confirmed) return;

       setIsActionInProgress(true);
       try {
           await invoke('stop_download', { courseId, deleteFiles });
       } catch (error) {
           console.error('Stop failed:', error);
       } finally {
           setIsActionInProgress(false);
       }
   };
   ```

5. Add UI buttons in download progress section:
   ```tsx
   {downloadState?.status === 'active' && (
       <>
           <button onClick={() => handlePause(courseId)} disabled={isActionInProgress}>
               Pause
           </button>
           <button onClick={() => handleStop(courseId, true)} disabled={isActionInProgress}>
               Stop
           </button>
       </>
   )}

   {downloadState?.status === 'paused' && (
       <>
           <button onClick={() => handleResume(courseId)} disabled={isActionInProgress}>
               Resume
           </button>
           <button onClick={() => handleStop(courseId, false)} disabled={isActionInProgress}>
               Stop
           </button>
           <div>Paused {formatTimeSince(downloadState.paused_at)}</div>
       </>
   )}
   ```

Restrictions:
- Do NOT break existing download functionality
- Must show confirmation for destructive stop action
- Disable buttons during actions
- Handle errors gracefully with user feedback

_Leverage:
- Existing CourseBrowser component structure
- React hooks for state management
- Tauri invoke() pattern

_Requirements: REQ-5 (Download Control UI), REQ-6 (Progress Tracking)

Success Criteria:
- UI compiles and renders without errors
- Buttons appear in correct states
- Confirmation dialog works
- Actions trigger backend commands
- Error handling works

Instructions:
1. Edit `.spec-workflow/specs/download-control/tasks.md`
2. Change this task status from `[ ]` to `[-]`
3. Modify CourseBrowser.tsx
4. Test in dev mode: `npm run tauri:dev`
5. Verify all buttons work
6. Change task status from `[-]` to `[x]`
```

---

## Task 10: Add Unit Tests

**Status**: `[ ]`

**Files**:
- `apps/ocw-offline/src-tauri/src/download_state.rs` (add test module)
- `apps/ocw-offline/src-tauri/src/download_controller.rs` (add test module)
- `apps/ocw-offline/src-tauri/src/db.rs` (add test cases)

**Description**:
Add comprehensive unit tests for download state, controller, and database functions.

**Changes**:
1. Add tests for download state serialization/deserialization
2. Add tests for file verification
3. Add tests for pause/resume state transitions
4. Add tests for database state functions

**Acceptance Criteria**:
- [ ] At least 3 tests in download_state.rs
- [ ] At least 3 tests in download_controller.rs
- [ ] At least 2 tests in db.rs for new functions
- [ ] All tests pass with `cargo test`
- [ ] Tests use in-memory SQLite

**Priority**: P1 (High)

**Requirements Implemented**: NFR-2, NFR-4

---

**_Prompt**:
```
Implement the task for spec download-control. First read the spec workflow guide, then implement the task:

Role: You are a Rust testing engineer expert in unit testing and async testing.

Task: Add comprehensive unit tests for download control modules following requirements NFR-2 and NFR-4.

Context:
- Read `design.md` section "Testing Strategy"
- Reference existing test patterns in db.rs
- Use `#[tokio::test]` for async tests
- Use in-memory SQLite for database tests

Changes Required:
1. Add to `download_state.rs`:
   ```rust
   #[cfg(test)]
   mod tests {
       use super::*;

       #[tokio::test]
       async fn test_save_and_restore_state() {
           // Create test state
           // Save to database
           // Restore from database
           // Assert fields match
       }

       #[tokio::test]
       async fn test_verify_partial_files_missing() {
           // Create state with nonexistent file
           // Verify should fail
       }

       #[test]
       fn test_download_status_serialization() {
           // Test serde serialization
           // Assert JSON format is correct
       }
   }
   ```

2. Add to `download_controller.rs`:
   ```rust
   #[cfg(test)]
   mod tests {
       use super::*;

       #[tokio::test]
       async fn test_pause_and_resume() {
           // Create controller
           // Start download
           // Pause
           // Verify state saved
           // Resume
           // Verify state restored
       }

       #[tokio::test]
       async fn test_stop_with_delete() {
           // Start download
           // Stop with delete=true
           // Verify files deleted
           // Verify state removed
       }
   }
   ```

3. Add to `db.rs` test module:
   ```rust
   #[tokio::test]
   async fn test_upsert_download_state() {
       let pool = setup_test_db().await;
       let state_json = "{\"test\": true}";

       upsert_download_state(&pool, 1, state_json, "paused").await.unwrap();

       let result = get_download_state(&pool, 1).await.unwrap().unwrap();
       assert_eq!(result.0, state_json);
       assert_eq!(result.1, "paused");
   }
   ```

Restrictions:
- Use `#[tokio::test]` for async tests
- Use in-memory database: `SqlitePool::connect("sqlite::memory:")`
- Tests must be independent
- Mock external dependencies

_Leverage:
- Existing test patterns from db.rs:389-530
- tokio test runtime
- sqlx in-memory SQLite

_Requirements: NFR-2 (Code Architecture), NFR-4 (Reliability)

Success Criteria:
- At least 8 tests total
- All tests pass with `cargo test`
- Tests cover success and failure cases
- Edge cases tested

Instructions:
1. Edit `.spec-workflow/specs/download-control/tasks.md`
2. Change this task status from `[ ]` to `[-]`
3. Add test modules to all 3 files
4. Run `cargo test` in src-tauri directory
5. Ensure all tests pass
6. Change task status from `[-]` to `[x]`
```

---

## Task Summary

**Total Tasks**: 10

**Estimated Effort**:
- Task 1 (Database Migration): 2 hours
- Task 2 (Download State Module): 4 hours
- Task 3 (DB State Functions): 2 hours
- Task 4 (Extend Downloader): 4 hours
- Task 5 (Download Controller): 6 hours
- Task 6 (Video Cancellation): 3 hours
- Task 7 (Tauri Commands): 2 hours
- Task 8 (TypeScript Types): 1 hour
- Task 9 (UI Integration): 3 hours
- Task 10 (Unit Tests): 3 hours

**Total**: ~30 hours

**Dependencies**:
- Task 3 depends on Task 1 (database table must exist)
- Task 5 depends on Tasks 2, 4 (needs state module and resumable downloader)
- Task 7 depends on Tasks 2, 5 (needs modules to expose)
- Task 9 depends on Tasks 7, 8 (needs commands and types)
- Task 10 depends on Tasks 2, 3, 5 (needs modules to test)

**Implementation Order**:
1. Task 1: Database Migration
2. Task 2: Download State Module
3. Task 3: DB State Functions
4. Task 4: Extend Downloader
5. Task 5: Download Controller
6. Task 6: Video Cancellation
7. Task 7: Tauri Commands
8. Task 8: TypeScript Types
9. Task 10: Unit Tests
10. Task 9: UI Integration (can be last/optional)

---

## Post-Implementation Checklist

After completing all tasks:

- [ ] All Rust code compiles: `cargo build` in src-tauri
- [ ] All Rust tests pass: `cargo test` in src-tauri
- [ ] All TypeScript compiles: `npm run build`
- [ ] App runs in dev mode: `npm run tauri:dev`
- [ ] Database migration runs successfully
- [ ] Pause/resume works for course downloads
- [ ] Pause/resume works for video downloads
- [ ] Stop with delete removes files correctly
- [ ] Stop without delete keeps files
- [ ] State persists across app restarts
- [ ] UI buttons appear in correct states
- [ ] Error handling works gracefully
- [ ] Multiple concurrent downloads can be controlled independently

---

## Notes

- Task 9 (UI Integration) is lower priority and can be implemented last
- All database functions must handle errors gracefully
- CancellationToken must be checked frequently during downloads
- File verification is critical for resume integrity
- Test with both fast and slow network connections
- Verify cross-platform compatibility (Windows, macOS, Linux)
