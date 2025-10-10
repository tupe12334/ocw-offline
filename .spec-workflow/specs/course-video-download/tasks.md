# Tasks: Course Video Download

## Overview

Implementation tasks for the course video download feature. Tasks are ordered for logical implementation flow and dependencies. Each task is atomic and focused on 1-3 files to maintain clear responsibility boundaries.

---

## Task 1: Create Video Scraper Module

**Status**: `[x]`

**Files**:
- `apps/ocw-offline/src-tauri/src/video_scraper.rs` (new file)

**Description**:
Create a new Rust module to extract YouTube video URLs and metadata from MIT OCW video gallery pages. This module handles HTML parsing and YouTube ID extraction.

**Changes**:
1. Create new file `video_scraper.rs` with public structs and functions
2. Define `VideoInfo` struct with YouTube metadata
3. Implement `has_video_gallery()` to detect video pages
4. Implement `extract_course_videos()` to scrape all videos from a course
5. Implement `parse_video_gallery()` to parse HTML and extract video data
6. Implement `extract_youtube_id()` helper to parse YouTube IDs from URLs

**Acceptance Criteria**:
- [ ] `VideoInfo` struct includes youtube_id, title, youtube_url, lecture_number fields
- [ ] `has_video_gallery()` correctly detects `/video_galleries/lecture-videos/` pages
- [ ] `extract_youtube_id()` validates YouTube IDs (11 characters, alphanumeric + _ -)
- [ ] `parse_video_gallery()` extracts video titles and YouTube embed URLs
- [ ] Module compiles without errors and follows existing Rust patterns
- [ ] Uses `scraper` crate for HTML parsing (matching `scraper.rs` patterns)

**Priority**: P0 (Critical)

**Requirements Implemented**: REQ-1, REQ-2

---

**_Prompt**:
```
Implement the task for spec course-video-download. First read the spec workflow guide, then implement the task:

Role: You are a Rust backend engineer specializing in web scraping and HTML parsing.

Task: Create video_scraper.rs module to extract YouTube video URLs from MIT OCW video gallery pages following requirements REQ-1 and REQ-2.

Context:
- Read `design.md` sections "Component 1: Video Scraper" and "Data Models"
- Reference existing HTML parsing patterns from `apps/ocw-offline/src-tauri/src/scraper.rs`
- Video gallery pages follow pattern: `{course_url}/video_galleries/lecture-videos/`
- YouTube videos are embedded via iframes: `<iframe src="https://www.youtube.com/embed/{VIDEO_ID}"></iframe>`

Changes Required:
1. Create `apps/ocw-offline/src-tauri/src/video_scraper.rs`

2. Add VideoInfo struct:
   ```rust
   use serde::{Deserialize, Serialize};

   #[derive(Debug, Clone, Serialize, Deserialize)]
   pub struct VideoInfo {
       pub youtube_id: String,           // "dQw4w9WgXcQ"
       pub title: String,                 // "Lecture 1: Introduction"
       pub youtube_url: String,           // "https://www.youtube.com/watch?v=dQw4w9WgXcQ"
       pub lecture_number: Option<u32>,   // Parsed from title
   }
   ```

3. Implement public functions (see design.md for full implementations):
   - `pub async fn has_video_gallery(course_url: &str) -> Result<bool>`
   - `pub async fn extract_course_videos(course_url: &str) -> Result<Vec<VideoInfo>>`
   - `async fn parse_video_gallery(html: &str) -> Result<Vec<VideoInfo>>`
   - `fn extract_youtube_id(iframe_src: &str) -> Option<String>`

4. Use regex for YouTube ID extraction: `youtube\.com/embed/([a-zA-Z0-9_-]{11})`

5. Validate YouTube IDs are exactly 11 characters

Restrictions:
- Do NOT modify existing scraper.rs
- Must use `reqwest::Client` for HTTP requests (pattern from scraper.rs)
- Must use `scraper::{Html, Selector}` for HTML parsing
- Use `anyhow::Result` for error handling
- All functions must be async where applicable

_Leverage:
- Existing `scraper.rs` patterns for HTTP requests and HTML parsing
- `reqwest::Client::new()` pattern
- `Html::parse_document()` and `Selector::parse()` from scraper crate

_Requirements: REQ-1 (Video Detection), REQ-2 (YouTube Video Extraction)

Success Criteria:
- Module compiles without errors
- Can detect video gallery pages (HTTP 200 vs 404)
- Successfully extracts YouTube IDs from iframe src attributes
- Extracts video titles from page HTML
- Returns empty vec if no videos found (not an error)
- Follows existing Rust patterns and error handling

Instructions:
1. Edit `.spec-workflow/specs/course-video-download/tasks.md`
2. Change this task status from `[ ]` to `[-]`
3. Create the new file with all required code
4. Test with `cargo check` in src-tauri directory
5. Change task status from `[-]` to `[x]`
```

---

## Task 2: Create Video Downloader Module

**Status**: `[x]`

**Files**:
- `apps/ocw-offline/src-tauri/src/video_downloader.rs` (new file)
- `apps/ocw-offline/src-tauri/Cargo.toml` (add rustube dependency)

**Description**:
Create a Rust module to manage rustube library integration, download orchestration, and progress tracking for YouTube video downloads using native Rust APIs.

**Changes**:
1. Add `rustube = "0.6"` dependency to Cargo.toml
2. Create new file `video_downloader.rs`
3. Define `VideoDownloadProgress` struct for progress events
4. Define `VideoDownloadStatus` enum (Queued, Downloading, Completed, Failed)
5. Implement `VideoDownloadManager` struct with storage path configuration
6. Implement `download_video()` to download single video with rustube API
7. Implement `download_videos_batch()` for concurrent downloads
8. Implement filename sanitization helper function

**Acceptance Criteria**:
- [ ] `rustube = "0.6"` added to Cargo.toml dependencies
- [ ] `VideoDownloadManager` initializes with storage path only (no external paths)
- [ ] `download_video()` uses rustube API to fetch video and select stream
- [ ] Stream selection filters for MP4 format with height <= 1080p
- [ ] Progress tracked via byte counting during download
- [ ] `download_videos_batch()` limits concurrent downloads (max 2-3)
- [ ] Failed downloads retry up to 3 times with exponential backoff
- [ ] Video files saved with sanitized filenames
- [ ] No external dependencies or subprocess management

**Priority**: P0 (Critical)

**Requirements Implemented**: REQ-3, REQ-4, REQ-7

---

**_Prompt**:
```
Implement the task for spec course-video-download. First read the spec workflow guide, then implement the task:

Role: You are a Rust async engineer specializing in native library integration and network programming.

Task: Create video_downloader.rs module to manage rustube library integration and video downloads following requirements REQ-3, REQ-4, and REQ-7.

Context:
- Read `design.md` sections "Component 2: Video Downloader" and "Data Models"
- Read `RUSTUBE_MIGRATION.md` for rustube architecture details
- Reference existing download patterns from `apps/ocw-offline/src-tauri/src/downloader.rs`
- rustube is a native Rust library (no external dependencies)
- Uses rustube::Video API for YouTube video metadata and streaming

Changes Required:
1. Add dependency to `apps/ocw-offline/src-tauri/Cargo.toml`:
   ```toml
   [dependencies]
   rustube = "0.6"
   ```

2. Create `apps/ocw-offline/src-tauri/src/video_downloader.rs`

3. Add progress structs:
   ```rust
   use serde::Serialize;
   use tokio::sync::mpsc;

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
       Completed,
       Failed(String),
   }
   ```

4. Implement VideoDownloadManager (see design.md for full implementation):
   - `pub fn new(storage_path: PathBuf) -> Self`
   - `pub async fn download_video(...) -> Result<VideoDownloadResult>`
   - `pub async fn download_videos_batch(...) -> Result<Vec<VideoDownloadResult>>`
   - `fn sanitize_filename(title: &str) -> String`

5. rustube video download implementation:
   ```rust
   pub async fn download_video(...) -> Result<VideoDownloadResult> {
       // 1. Fetch video from YouTube
       let video = rustube::Video::from_id(&video_info.youtube_id).await?;

       // 2. Select best quality MP4 stream (<= 1080p)
       let stream = video.streams()
           .iter()
           .filter(|s| s.includes_video_track && s.mime.contains("mp4"))
           .filter(|s| s.height.unwrap_or(0) <= 1080)
           .max_by_key(|s| s.height.unwrap_or(0))
           .ok_or("No suitable stream found")?;

       // 3. Download content
       let content = stream.download().await?;

       // 4. Save to file
       let filename = sanitize_filename(&video_info.title);
       let output_path = output_dir.join(format!("{}.mp4", filename));
       tokio::fs::write(&output_path, &content).await?;

       Ok(VideoDownloadResult { ... })
   }
   ```

6. Use `futures::stream::buffer_unordered(max_concurrent)` for batch downloads

Restrictions:
- Do NOT modify existing downloader.rs
- Must use rustube::Video API (no subprocess management)
- Use `tokio::fs` for file operations
- Use `tokio::sync::mpsc` channel for progress updates
- Implement retry logic with exponential backoff (1s, 2s, 4s)
- Sanitize filenames to remove special characters
- NO external CLI tools or Python dependencies

_Leverage:
- Progress callback pattern from `downloader.rs::DownloadProgress`
- Concurrent execution pattern from `downloader.rs::download_batch()`
- `futures::stream` utilities
- rustube crate documentation

_Requirements: REQ-3 (YouTube Integration via rustube), REQ-4 (Progress Tracking), REQ-7 (Resume/Error Handling)

Success Criteria:
- Module compiles without errors
- rustube dependency added to Cargo.toml
- Downloads videos successfully using rustube API
- Stream selection works correctly (MP4, <= 1080p)
- Progress updates emitted via channel
- Concurrent downloads work with buffer_unordered
- Retry logic handles network errors
- Filenames are safe for all filesystems
- Zero external dependencies

Instructions:
1. Edit `.spec-workflow/specs/course-video-download/tasks.md`
2. Change this task status from `[ ]` to `[-]`
3. Add rustube dependency to Cargo.toml
4. Create the new file with all required code
5. Test with `cargo check` in src-tauri directory
6. (Optional) Test with real YouTube videos if available
7. Change task status from `[-]` to `[x]`
```

---

## Task 3: Extend Database Module with Video Functions

**Status**: `[x]`

**Files**:
- `apps/ocw-offline/src-tauri/src/db.rs` (modify existing)

**Description**:
Add video-specific database functions to existing db.rs module. Reuse the existing `course_content` table (no schema changes needed).

**Changes**:
1. Add `insert_videos()` function to insert video metadata
2. Add `update_video_download_status()` to mark videos as downloaded
3. Add `get_course_videos()` to query videos for a course
4. Add `mark_video_failed()` to record download failures
5. All functions use existing `course_content` table with `content_type = 'video'`

**Acceptance Criteria**:
- [ ] `insert_videos()` inserts multiple videos in single transaction
- [ ] Videos inserted with `content_type='video'`, `downloaded=false`, `file_path=NULL`
- [ ] `update_video_download_status()` updates `downloaded`, `file_path`, `size_bytes`
- [ ] `get_course_videos()` filters by `content_type='video'`
- [ ] No new tables created (reuses existing `course_content` table)
- [ ] All functions follow existing error handling patterns

**Priority**: P0 (Critical)

**Requirements Implemented**: REQ-5

---

**_Prompt**:
```
Implement the task for spec course-video-download. First read the spec workflow guide, then implement the task:

Role: You are a Rust database engineer specializing in SQLite and sqlx.

Task: Extend db.rs with video database functions following requirement REQ-5, reusing the existing course_content table.

Context:
- Read `design.md` section "Component 3: Database Extensions"
- Existing `course_content` table at `db.rs:66-82` already supports videos
- Schema: `id, course_id, content_type, title, url, file_path, downloaded, size_bytes`
- No schema changes needed - just set `content_type='video'`

Changes Required:
1. Add to `apps/ocw-offline/src-tauri/src/db.rs` (after existing functions):

2. Implement `insert_videos()`:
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

3. Implement `update_video_download_status()` (see design.md for full implementation)

4. Implement `get_course_videos()`:
   ```rust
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
   ```

5. Implement `mark_video_failed()` to log errors in database

Restrictions:
- Do NOT create new tables
- Do NOT modify existing `CourseContent` struct
- Use existing `content_type` field to differentiate videos
- Follow transaction patterns from `upsert_courses()`
- Use `anyhow::Result` for error handling

_Leverage:
- Existing `CourseContent` struct (no modifications needed)
- Transaction pattern from `upsert_courses()` at db.rs:199-236
- Query pattern from `get_course_content()` at db.rs:148-157
- Error handling from existing functions

_Requirements: REQ-5 (Database Integration and Tracking)

Success Criteria:
- All 4 functions compile without errors
- `insert_videos()` handles empty vec gracefully
- `update_video_download_status()` only updates video content_type
- `get_course_videos()` returns empty vec if no videos
- Functions follow existing code style and patterns

Instructions:
1. Edit `.spec-workflow/specs/course-video-download/tasks.md`
2. Change this task status from `[ ]` to `[-]`
3. Add all 4 functions to db.rs
4. Test with `cargo check` in src-tauri directory
5. Change task status from `[-]` to `[x]`
```

---

## Task 4: Add Tauri Commands for Video Operations

**Status**: `[x]`

**Files**:
- `apps/ocw-offline/src-tauri/src/lib.rs` (modify existing)
- `apps/ocw-offline/src-tauri/src/video_scraper.rs` (import)
- `apps/ocw-offline/src-tauri/src/video_downloader.rs` (import)

**Description**:
Add new Tauri commands to expose video functionality to the frontend. Integrate scraper, downloader, and database modules.

**Changes**:
1. Add module declarations for `video_scraper` and `video_downloader` at top of lib.rs
2. Implement `detect_course_videos` command (scrape + save to DB)
3. Implement `download_course_videos` command (orchestrate download)
4. Implement `get_course_videos` command (query video status)
5. Register all 3 new commands in `invoke_handler!` macro

**Acceptance Criteria**:
- [ ] Module declarations added: `mod video_scraper;` and `mod video_downloader;`
- [ ] `detect_course_videos` calls scraper and inserts to database
- [ ] `download_course_videos` downloads all videos for a course using rustube
- [ ] `get_course_videos` returns video status from database
- [ ] All 3 commands registered in `invoke_handler!` macro
- [ ] Error handling follows existing pattern: `Result<T, String>` with `.map_err(|e| e.to_string())`
- [ ] No yt-dlp installation check needed (rustube is bundled)

**Priority**: P0 (Critical)

**Requirements Implemented**: REQ-6, NFR-2

---

**_Prompt**:
```
Implement the task for spec course-video-download. First read the spec workflow guide, then implement the task:

Role: You are a Tauri backend engineer expert in IPC and async Rust.

Task: Add 3 new Tauri commands to lib.rs to expose video functionality following requirement REQ-6 and NFR-2.

Context:
- Read `design.md` section "Component 4: Tauri Commands"
- Read `RUSTUBE_MIGRATION.md` for rustube changes
- Existing commands at `lib.rs:15-87`
- `invoke_handler!` macro at `lib.rs:265-276`
- Must import and use `video_scraper` and `video_downloader` modules
- NO yt-dlp installation check needed (rustube is bundled)

Changes Required:
1. Add module declarations after line 3:
   ```rust
   mod video_scraper;
   mod video_downloader;
   ```

2. Implement 3 new commands (full implementations in design.md):

   a) `detect_course_videos` - Scrape videos and save to DB:
   ```rust
   #[tauri::command]
   async fn detect_course_videos(
       state: State<'_, AppState>,
       course_url: String,
       course_id: i64,
   ) -> Result<Vec<video_scraper::VideoInfo>, String> {
       // Check for video gallery
       // Extract videos
       // Insert to database
       // Return video list
   }
   ```

   b) `download_course_videos` - Download all videos using rustube:
   ```rust
   #[tauri::command]
   async fn download_course_videos(
       state: State<'_, AppState>,
       course_id: i64,
       course_slug: String,
   ) -> Result<String, String> {
       // Get videos from DB
       // Create VideoDownloadManager (no yt-dlp path needed)
       // Download with progress channel
       // Update DB with results
       // Return success message
   }
   ```

   c) `get_course_videos` - Query video status:
   ```rust
   #[tauri::command]
   async fn get_course_videos(
       state: State<'_, AppState>,
       course_id: i64,
   ) -> Result<Vec<db::CourseContent>, String>
   ```

3. REMOVE `check_yt_dlp_available` command if it exists (no longer needed)

4. Register commands in `invoke_handler!` at line 265:
   ```rust
   .invoke_handler(tauri::generate_handler![
       // ... existing commands ...
       detect_course_videos,
       download_course_videos,
       get_course_videos,
       // NOTE: check_yt_dlp_available removed - no longer needed with rustube
   ])
   ```

Restrictions:
- Do NOT modify existing commands
- Follow error handling pattern: `Result<T, String>` with `.map_err(|e| e.to_string())`
- Use `AppState` for database and storage_path access
- Must lock mutexes properly with `.lock().await`
- Use `tokio::spawn` for background tasks if needed

_Leverage:
- Command pattern from `download_course` at lib.rs:55-81
- AppState access from `get_all_courses` at lib.rs:43-52
- Error handling from existing commands
- Database pool locking pattern

_Requirements: REQ-6 (User Control), NFR-2 (Code Architecture - Tauri Commands)

Success Criteria:
- All 3 commands compile without errors
- Commands properly access AppState
- VideoDownloadManager initialized without yt-dlp path
- Error messages are user-friendly
- Commands follow existing code patterns
- invoke_handler macro includes all new commands
- check_yt_dlp_available removed if present
- Cargo build succeeds
- Zero external dependencies

Instructions:
1. Edit `.spec-workflow/specs/course-video-download/tasks.md`
2. Change this task status from `[ ]` to `[-]`
3. Add module declarations and implement all 3 commands
4. Remove check_yt_dlp_available command if it exists
5. Register commands in invoke_handler
6. Test with `cargo build` in src-tauri directory
7. Change task status from `[-]` to `[x]`
```

---

## Task 5: Add TypeScript Types for Video Data

**Status**: `[x]`

**Files**:
- `apps/ocw-offline/src/types.ts` (modify existing)

**Description**:
Add TypeScript interfaces for video data structures to match Rust backend types. Enable type-safe frontend-backend communication.

**Changes**:
1. Add `VideoInfo` interface matching Rust `VideoInfo` struct
2. Add `VideoDownloadProgress` interface for progress events
3. Add `VideoDownloadStatus` type union
4. Ensure interfaces match Rust serialization (snake_case fields)

**Acceptance Criteria**:
- [ ] `VideoInfo` interface includes youtube_id, title, youtube_url, lecture_number
- [ ] `VideoDownloadProgress` includes all progress fields (current_video, percentage, etc.)
- [ ] `VideoDownloadStatus` type union matches Rust enum variants
- [ ] Field names match Rust serialization (snake_case, not camelCase)
- [ ] TypeScript compiles without errors

**Priority**: P1 (High)

**Requirements Implemented**: NFR-4

---

**_Prompt**:
```
Implement the task for spec course-video-download. First read the spec workflow guide, then implement the task:

Role: You are a TypeScript developer specializing in type systems and Rust-TypeScript integration.

Task: Add TypeScript interfaces for video data to types.ts following requirement NFR-4.

Context:
- Read `design.md` section "Data Models"
- Existing types at `apps/ocw-offline/src/types.ts`
- Types must match Rust serialization (serde uses snake_case by default)

Changes Required:
1. Add to `apps/ocw-offline/src/types.ts` (at end of file):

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
  status: VideoDownloadStatus;
}

export type VideoDownloadStatus =
  | { Queued: null }
  | { Downloading: null }
  | { Converting: null }
  | { Completed: null }
  | { Failed: string };
```

Note: Rust enum serialization requires object format for variants with data.

Restrictions:
- Do NOT modify existing type interfaces
- Use snake_case for field names (matches Rust serde default)
- Use number for integers (TypeScript doesn't distinguish i64 vs u32)
- Use null instead of undefined for optional fields

_Leverage:
- Existing types.ts structure and patterns
- CourseInfo interface as reference

_Requirements: NFR-4 (Usability - Type Safety)

Success Criteria:
- All interfaces compile without TypeScript errors
- Field names match Rust serialization exactly
- Types are exported for use in components
- Follows existing types.ts patterns

Instructions:
1. Edit `.spec-workflow/specs/course-video-download/tasks.md`
2. Change this task status from `[ ]` to `[-]`
3. Add all type definitions to types.ts
4. Run `npm run build` to check for TypeScript errors
5. Change task status from `[-]` to `[x]`
```

---

## Task 6: Add Video Download UI Integration (Optional)

**Status**: `[x]`

**Files**:
- `apps/ocw-offline/src/components/CourseBrowser.tsx` (modify existing)

**Description**:
Integrate video download functionality into existing course browser UI. Add "Download with videos" checkbox and progress display.

**Changes**:
1. Add state for video download option (checkbox)
2. Call `detect_course_videos` when downloading course
3. Call `download_course_videos` if user opted in
4. Display video download progress
5. Show error if yt-dlp not installed

**Acceptance Criteria**:
- [ ] Checkbox appears: "Include videos (requires yt-dlp)"
- [ ] Video detection runs automatically when course selected
- [ ] Progress shows "Downloading videos: 5/24 (21%)"
- [ ] Clear error if yt-dlp missing with installation instructions
- [ ] Videos download after course materials complete
- [ ] UI remains responsive during video downloads

**Priority**: P2 (Medium) - Can be implemented later

**Requirements Implemented**: REQ-6, REQ-8, NFR-4

---

**_Prompt**:
```
Implement the task for spec course-video-download. First read the spec workflow guide, then implement the task:

Role: You are a React frontend engineer specializing in UI integration and async state management.

Task: Integrate video download functionality into CourseBrowser component following requirements REQ-6, REQ-8, NFR-4.

Context:
- Read `design.md` for UI integration patterns
- Existing CourseBrowser at `apps/ocw-offline/src/components/CourseBrowser.tsx`
- Must use Tauri `invoke()` to call backend commands
- Video downloads should not block course material downloads

Changes Required:
1. Import types:
   ```typescript
   import { VideoInfo, VideoDownloadProgress } from '../types';
   import { invoke } from '@tauri-apps/api/core';
   ```

2. Add state:
   ```typescript
   const [includeVideos, setIncludeVideos] = useState(false);
   const [videoProgress, setVideoProgress] = useState<VideoDownloadProgress | null>(null);
   const [ytDlpAvailable, setYtDlpAvailable] = useState(true);
   ```

3. Check yt-dlp on mount:
   ```typescript
   useEffect(() => {
     invoke<boolean>('check_yt_dlp_available')
       .then(setYtDlpAvailable)
       .catch(() => setYtDlpAvailable(false));
   }, []);
   ```

4. Add checkbox to download dialog:
   ```tsx
   <label>
     <input
       type="checkbox"
       checked={includeVideos}
       onChange={(e) => setIncludeVideos(e.target.checked)}
       disabled={!ytDlpAvailable}
     />
     Include videos {!ytDlpAvailable && '(yt-dlp not installed)'}
   </label>
   ```

5. In download handler, call video commands if includeVideos is true

6. Display video progress during download

Restrictions:
- Do NOT block course material download on video detection
- Must handle yt-dlp missing gracefully
- Show clear error messages
- Videos should download AFTER materials complete
- Maintain existing download functionality

_Leverage:
- Existing CourseBrowser component patterns
- `invoke()` usage from existing code
- React state management patterns

_Requirements: REQ-6 (User Control), REQ-8 (Playback Integration - partial), NFR-4 (Usability)

Success Criteria:
- UI compiles and renders without errors
- Checkbox appears and works correctly
- yt-dlp check runs on mount
- Video downloads work when checkbox enabled
- Clear feedback shown to user
- Existing functionality not broken

Instructions:
1. Edit `.spec-workflow/specs/course-video-download/tasks.md`
2. Change this task status from `[ ]` to `[-]`
3. Modify CourseBrowser.tsx with all changes
4. Test in dev mode: `npm run tauri:dev`
5. Verify checkbox and download flow
6. Change task status from `[-]` to `[x]`
```

---

## Task 7: Add Unit Tests for Video Modules

**Status**: `[x]`

**Files**:
- `apps/ocw-offline/src-tauri/src/video_scraper.rs` (add test module)
- `apps/ocw-offline/src-tauri/src/video_downloader.rs` (add test module)
- `apps/ocw-offline/src-tauri/src/db.rs` (add video test cases)

**Description**:
Add comprehensive unit tests for video scraper, downloader, and database functions.

**Changes**:
1. Add `#[cfg(test)]` module to `video_scraper.rs`
2. Test YouTube ID extraction from various URL formats
3. Test video gallery HTML parsing
4. Add tests to `video_downloader.rs` for yt-dlp detection
5. Add tests to `db.rs` for video database operations

**Acceptance Criteria**:
- [ ] At least 3 tests in `video_scraper.rs` (ID extraction, parsing, validation)
- [ ] At least 2 tests in `video_downloader.rs` (yt-dlp check, progress parsing)
- [ ] At least 3 tests in `db.rs` (insert, update, query videos)
- [ ] All tests pass with `cargo test`
- [ ] Tests use in-memory SQLite for database tests
- [ ] Mock HTTP responses for scraper tests

**Priority**: P1 (High)

**Requirements Implemented**: NFR-2, NFR-3

---

**_Prompt**:
```
Implement the task for spec course-video-download. First read the spec workflow guide, then implement the task:

Role: You are a Rust testing engineer expert in unit testing and async Rust.

Task: Add comprehensive unit tests for video modules following requirements NFR-2 and NFR-3.

Context:
- Read `design.md` section "Testing Strategy → Unit Testing"
- Reference existing test module in `db.rs:281-423`
- Use `#[tokio::test]` for async tests
- Use in-memory SQLite for database tests

Changes Required:
1. Add to `video_scraper.rs` (at end):
   ```rust
   #[cfg(test)]
   mod tests {
       use super::*;

       #[test]
       fn test_extract_youtube_id() {
           let id = extract_youtube_id("https://www.youtube.com/embed/dQw4w9WgXcQ");
           assert_eq!(id, Some("dQw4w9WgXcQ".to_string()));

           let id = extract_youtube_id("invalid");
           assert_eq!(id, None);
       }

       #[tokio::test]
       async fn test_parse_video_gallery() {
           let html = r#"
               <iframe src="https://www.youtube.com/embed/abc123XYZ_-"></iframe>
               <h3>Lecture 1: Introduction</h3>
           "#;
           let videos = parse_video_gallery(html).await.unwrap();
           assert_eq!(videos.len(), 1);
           assert_eq!(videos[0].youtube_id, "abc123XYZ_-");
       }

       // Add more tests...
   }
   ```

2. Add to `video_downloader.rs`:
   ```rust
   #[cfg(test)]
   mod tests {
       use super::*;

       #[tokio::test]
       async fn test_check_yt_dlp_installed() {
           // Test passes if yt-dlp installed OR returns appropriate error
           let result = VideoDownloadManager::check_yt_dlp_installed().await;
           // Just verify it doesn't panic
           assert!(result.is_ok() || result.is_err());
       }

       // Add progress parsing test
   }
   ```

3. Add to `db.rs` test module:
   ```rust
   #[tokio::test]
   async fn test_insert_and_get_videos() {
       let pool = setup_test_db().await;

       let videos = vec![
           crate::video_scraper::VideoInfo {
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
   }
   ```

Restrictions:
- Use `#[tokio::test]` for async tests
- Use `#[test]` for sync tests
- Mock external dependencies (HTTP, yt-dlp process)
- Use in-memory database for DB tests
- Tests must run independently

_Leverage:
- Existing test patterns from `db.rs:281-423`
- `setup_test_db()` helper function
- tokio test runtime
- sqlx in-memory SQLite

_Requirements: NFR-2 (Code Architecture - Testing), NFR-3 (Security - Validation)

Success Criteria:
- At least 8 tests total across all modules
- All tests pass with `cargo test`
- Tests cover success and failure cases
- Edge cases tested (empty input, invalid IDs, etc.)
- Tests run quickly (<5 seconds total)

Instructions:
1. Edit `.spec-workflow/specs/course-video-download/tasks.md`
2. Change this task status from `[ ]` to `[-]`
3. Add test modules to all 3 files
4. Implement all test functions
5. Run `cargo test` in src-tauri directory
6. Ensure all tests pass
7. Change task status from `[-]` to `[x]`
```

---

## Task 8: Add Integration and E2E Tests

**Status**: `[x]`

**Files**:
- `apps/ocw-offline/src-tauri/tests/integration_video.rs` (new file)

**Description**:
Add integration tests for full video download workflow. These tests require yt-dlp to be installed and network access.

**Changes**:
1. Create integration test file
2. Test full video scraping workflow (requires network)
3. Test full video download workflow (requires yt-dlp + network)
4. Test database persistence across operations
5. Mark tests with `#[ignore]` so they don't run in CI

**Acceptance Criteria**:
- [ ] Integration test scrapes real MIT OCW course page
- [ ] Integration test downloads real YouTube video (small test video)
- [ ] Tests verify database is updated correctly
- [ ] Tests clean up downloaded files after completion
- [ ] All tests marked with `#[ignore]` for manual execution
- [ ] Tests pass when run manually with `cargo test -- --ignored`

**Priority**: P2 (Medium)

**Requirements Implemented**: All (end-to-end validation)

---

**_Prompt**:
```
Implement the task for spec course-video-download. First read the spec workflow guide, then implement the task:

Role: You are a QA engineer specializing in integration testing and test automation.

Task: Create integration tests for full video download workflow covering all requirements.

Context:
- Read `design.md` section "Testing Strategy → Integration Testing"
- Tests require yt-dlp installed and network access
- Use small public domain test video for downloads
- Tests should clean up after themselves

Changes Required:
1. Create `apps/ocw-offline/src-tauri/tests/integration_video.rs`:

```rust
use ocw_offline::{video_scraper, video_downloader, db};
use std::path::PathBuf;
use tokio;

#[tokio::test]
#[ignore] // Requires network
async fn test_scrape_real_ocw_course() {
    let course_url = "https://ocw.mit.edu/courses/6-1200j-mathematics-for-computer-science-spring-2024/";

    let has_videos = video_scraper::has_video_gallery(course_url)
        .await
        .unwrap();

    if has_videos {
        let videos = video_scraper::extract_course_videos(course_url)
            .await
            .unwrap();

        assert!(!videos.is_empty(), "Should find videos in course");
        assert_eq!(videos[0].youtube_id.len(), 11, "YouTube ID should be 11 chars");
        assert!(!videos[0].title.is_empty(), "Video should have title");
    }
}

#[tokio::test]
#[ignore] // Requires yt-dlp and network
async fn test_full_video_download_flow() {
    let storage = PathBuf::from("/tmp/ocw-test-video");
    let manager = video_downloader::VideoDownloadManager::new(storage.clone());

    // Use short public domain test video
    let video = video_scraper::VideoInfo {
        youtube_id: "jNQXAC9IVRw".to_string(),
        title: "Test Video".to_string(),
        youtube_url: "https://www.youtube.com/watch?v=jNQXAC9IVRw".to_string(),
        lecture_number: Some(1),
    };

    let output_dir = storage.join("videos");
    tokio::fs::create_dir_all(&output_dir).await.unwrap();

    let (tx, _rx) = tokio::sync::mpsc::channel(10);

    let result = manager.download_video(&video, &output_dir, tx)
        .await
        .unwrap();

    assert!(result.success, "Download should succeed");
    assert!(result.file_path.is_some(), "Should have file path");
    assert!(result.file_size.unwrap() > 0, "File should have size");

    // Cleanup
    tokio::fs::remove_dir_all(&storage).await.ok();
}
```

2. Add database integration test

3. Add test for full scrape → insert → download → update flow

Restrictions:
- All tests must use `#[ignore]` attribute
- Tests must clean up files in `finally` or on completion
- Use `/tmp` or temp directory for test files
- Do NOT commit large downloaded files
- Tests should be idempotent (can run multiple times)

_Leverage:
- tokio test runtime
- video_scraper, video_downloader, db modules
- PathBuf and tokio::fs for file operations

_Requirements: All requirements (end-to-end validation)

Success Criteria:
- At least 2 integration tests implemented
- Tests pass when run manually: `cargo test -- --ignored`
- Tests clean up after themselves
- Tests use small video files (<10MB)
- Tests verify full workflow from scrape to download

Instructions:
1. Edit `.spec-workflow/specs/course-video-download/tasks.md`
2. Change this task status from `[ ]` to `[-]`
3. Create integration test file
4. Implement all test functions
5. Run `cargo test -- --ignored` to test manually
6. Verify tests pass and clean up
7. Change task status from `[-]` to `[x]`
```

---

## Task Summary

**Total Tasks**: 8

**Estimated Effort**:
- Task 1 (Video Scraper): 3 hours
- Task 2 (Video Downloader): 5 hours
- Task 3 (Database Functions): 2 hours
- Task 4 (Tauri Commands): 3 hours
- Task 5 (TypeScript Types): 1 hour
- Task 6 (UI Integration): 3 hours
- Task 7 (Unit Tests): 3 hours
- Task 8 (Integration Tests): 2 hours

**Total**: ~22 hours

**Dependencies**:
- Task 3 depends on Task 1 (needs VideoInfo type)
- Task 4 depends on Tasks 1, 2, 3 (needs all backend modules)
- Task 5 can be done independently
- Task 6 depends on Tasks 4, 5 (needs commands and types)
- Task 7 depends on Tasks 1, 2, 3 (needs modules to test)
- Task 8 depends on all Tasks 1-4 (full integration)

**Implementation Order**:
1. Task 1: Video Scraper
2. Task 2: Video Downloader
3. Task 3: Database Functions
4. Task 4: Tauri Commands
5. Task 5: TypeScript Types
6. Task 7: Unit Tests (validate Tasks 1-3)
7. Task 6: UI Integration (optional, can be deferred)
8. Task 8: Integration Tests (manual validation)

---

## Post-Implementation Checklist

After completing all tasks:

- [ ] All Rust code compiles: `cargo build` in src-tauri
- [ ] All Rust tests pass: `cargo test` in src-tauri
- [ ] All TypeScript compiles: `npm run build`
- [ ] App runs in dev mode: `npm run tauri:dev`
- [ ] yt-dlp detection works correctly
- [ ] Video scraping extracts YouTube IDs correctly
- [ ] Video downloads work with yt-dlp installed
- [ ] Progress tracking displays in console/UI
- [ ] Database stores video metadata correctly
- [ ] Failed downloads are retried
- [ ] Error handling works gracefully
- [ ] Integration tests pass manually: `cargo test -- --ignored`

---

## Notes

- Task 6 (UI Integration) is optional and can be implemented later
- Integration tests (Task 8) require manual execution with `--ignored` flag
- yt-dlp must be installed separately by users (not bundled)
- Video downloads may be large - warn users about storage space
- Test with both video-enabled and video-disabled courses
- Verify cross-platform compatibility (Windows, macOS, Linux)
