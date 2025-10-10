# Tasks: Filesystem-Based Download State Detection

## Overview

Implementation tasks for filesystem-based download state detection. Tasks are ordered for logical implementation flow and dependencies. Each task is atomic and focused on 1-3 files to maintain clear responsibility boundaries.

---

## Task 1: Create Filesystem State Detection Module

**Status**: `[x]`

**Files**:
- `apps/ocw-offline/src-tauri/src/download_state.rs` (new file)

**Description**:
Create a new Rust module dedicated to filesystem-based download state detection. This module provides helper functions to check if courses and videos are downloaded by examining the filesystem rather than querying the database.

**Changes**:
1. Create new file `download_state.rs` with public helper functions
2. Implement `is_course_downloaded(storage_path, course_slug) -> bool`
3. Implement `is_video_downloaded(file_path) -> bool`
4. Implement `get_course_download_path(storage_path, course_slug) -> PathBuf`
5. Implement `get_download_completeness(course_path) -> DownloadState` enum
6. Add file existence checks with size validation (> 0 bytes)
7. Add error handling that returns `false` on filesystem errors (safe default)

**Acceptance Criteria**:
- [x] Module compiles without errors
- [x] `is_course_downloaded()` checks if `{storage}/courses/{slug}.zip` exists and has size > 0
- [x] `is_video_downloaded()` checks if video file exists and has size > 0
- [x] `get_course_download_path()` constructs correct path following existing convention
- [x] All functions handle filesystem errors gracefully (return false, don't panic)
- [x] No external dependencies added (uses only `std::path`, `std::fs`)
- [x] Functions are public and well-documented with doc comments

**Priority**: P0 (Critical)

**Requirements Implemented**: REQ-1, REQ-2, REQ-4

---

**_Prompt**:
```
Implement the task for spec filesystem-based-download-state. First read the spec workflow guide, then implement the task:

Role: You are a Rust backend engineer specializing in filesystem operations and error handling.

Task: Create download_state.rs module with filesystem-based state detection functions following requirements REQ-1, REQ-2, and REQ-4.

Context:
- Read `design.md` section "Component 1: Filesystem State Detection Module"
- Existing courses stored at: `{storage_path}/courses/{course_slug}.zip`
- Existing videos stored at: `{storage_path}/courses/{course_slug}/videos/{video_name}.mp4`
- Reference storage path usage in `apps/ocw-offline/src-tauri/src/lib.rs` (lines 62-76)

Changes Required:
1. Create `apps/ocw-offline/src-tauri/src/download_state.rs`

2. Add module with helper functions:
   ```rust
   use std::path::{Path, PathBuf};

   /// Check if course is downloaded by verifying ZIP file exists
   pub fn is_course_downloaded(storage_path: &Path, course_slug: &str) -> bool {
       let zip_path = get_course_download_path(storage_path, course_slug);
       zip_path.exists() && zip_path.metadata().map(|m| m.len() > 0).unwrap_or(false)
   }

   /// Check if video is downloaded by verifying file exists
   pub fn is_video_downloaded(file_path: &Path) -> bool {
       file_path.exists() && file_path.metadata().map(|m| m.len() > 0).unwrap_or(false)
   }

   /// Get expected download path for a course
   pub fn get_course_download_path(storage_path: &Path, course_slug: &str) -> PathBuf {
       storage_path.join("courses").join(format!("{}.zip", course_slug))
   }

   /// Download completeness state
   #[derive(Debug, Clone, Copy, PartialEq, Eq)]
   pub enum DownloadState {
       Complete,
       Partial,
       None,
   }

   pub fn get_download_completeness(course_path: &Path) -> DownloadState {
       if course_path.exists() {
           DownloadState::Complete
       } else {
           DownloadState::None
       }
   }
   ```

Restrictions:
- Do NOT modify existing modules
- Use ONLY standard library (`std::path`, `std::fs`)
- Functions MUST return `false` on errors (do not panic or propagate errors)
- All functions MUST check file size > 0 to detect failed downloads
- Follow existing Rust patterns and naming conventions

_Leverage:
- Path construction pattern from `lib.rs::download_course()` (line 62-76)
- Storage path structure already defined

_Requirements: REQ-1 (Course State Detection), REQ-2 (Video State Detection), REQ-4 (Helper Functions)

Success Criteria:
- Module compiles without errors
- All functions work correctly for existing file paths
- Graceful error handling (no panics)
- Functions are performant (direct filesystem checks, no caching yet)
- Code follows Rust best practices

Instructions:
1. Edit `.spec-workflow/specs/filesystem-based-download-state/tasks.md`
2. Change this task status from `[ ]` to `[-]`
3. Create the new file with all required code
4. Test with `cargo check` in src-tauri directory
5. Change task status from `[-]` to `[x]`
```

---

## Task 2: Add Module Declaration and Tests

**Status**: `[x]`

**Files**:
- `apps/ocw-offline/src-tauri/src/lib.rs` (modify existing - add module declaration)
- `apps/ocw-offline/src-tauri/src/download_state.rs` (add tests)

**Description**:
Declare the new `download_state` module in `lib.rs` and add comprehensive unit tests to the module to verify all helper functions work correctly.

**Changes**:
1. Add `mod download_state;` declaration at top of `lib.rs` (after line 6)
2. Add `#[cfg(test)]` test module to `download_state.rs`
3. Write tests for `is_course_downloaded()` (exists, missing, zero-byte)
4. Write tests for `is_video_downloaded()` (exists, missing, zero-byte)
5. Write tests for `get_course_download_path()` (path construction)
6. Write tests for `get_download_completeness()`
7. Use `tempfile` crate for temporary test directories

**Acceptance Criteria**:
- [x] Module is properly declared in `lib.rs`
- [x] At least 6 unit tests implemented (12 tests added)
- [x] Tests cover success cases (files exist)
- [x] Tests cover failure cases (files missing, zero-byte files)
- [x] Tests use temporary directories (no hardcoded paths)
- [x] All tests pass with `cargo test`

**Priority**: P0 (Critical)

**Requirements Implemented**: REQ-4, REQ-7

---

**_Prompt**:
```
Implement the task for spec filesystem-based-download-state. First read the spec workflow guide, then implement the task:

Role: You are a Rust testing engineer expert in unit testing and test-driven development.

Task: Add module declaration and comprehensive unit tests for download_state module following requirements REQ-4 and REQ-7.

Context:
- Read `design.md` section "Testing Strategy → Unit Testing"
- Module created in Task 1: `apps/ocw-offline/src-tauri/src/download_state.rs`
- Reference existing test patterns from `apps/ocw-offline/src-tauri/src/db.rs` (lines 484+)

Changes Required:
1. Modify `apps/ocw-offline/src-tauri/src/lib.rs`:
   - Add `mod download_state;` after line 6 (after `pub mod video_downloader;`)

2. Add to `apps/ocw-offline/src-tauri/src/download_state.rs` (at end of file):
   ```rust
   #[cfg(test)]
   mod tests {
       use super::*;
       use std::fs;
       use tempfile::TempDir;

       #[test]
       fn test_is_course_downloaded_exists() {
           let temp_dir = TempDir::new().unwrap();
           let storage_path = temp_dir.path();
           let courses_dir = storage_path.join("courses");
           fs::create_dir_all(&courses_dir).unwrap();

           let zip_path = courses_dir.join("6-001.zip");
           fs::write(&zip_path, b"fake zip content").unwrap();

           assert!(is_course_downloaded(storage_path, "6-001"));
       }

       #[test]
       fn test_is_course_downloaded_missing() {
           let temp_dir = TempDir::new().unwrap();
           let storage_path = temp_dir.path();

           assert!(!is_course_downloaded(storage_path, "6-001"));
       }

       #[test]
       fn test_is_course_downloaded_zero_bytes() {
           let temp_dir = TempDir::new().unwrap();
           let storage_path = temp_dir.path();
           let courses_dir = storage_path.join("courses");
           fs::create_dir_all(&courses_dir).unwrap();

           let zip_path = courses_dir.join("6-001.zip");
           fs::write(&zip_path, b"").unwrap();

           assert!(!is_course_downloaded(storage_path, "6-001"));
       }

       // Add more tests for is_video_downloaded, get_course_download_path, etc.
   }
   ```

Restrictions:
- Do NOT modify existing tests in other modules
- Use `tempfile::TempDir` for all filesystem tests
- Tests MUST be isolated (no shared state)
- Tests MUST clean up after themselves (TempDir handles this)
- Follow existing test patterns from `db.rs`

_Leverage:
- Test patterns from `db.rs::tests` module (line 484+)
- `tempfile` crate for temporary directories

_Requirements: REQ-4 (Helper Functions Testing), REQ-7 (Edge Case Handling)

Success Criteria:
- Module properly declared and accessible
- At least 6 comprehensive tests implemented
- All tests pass with `cargo test`
- Tests use temporary directories (no filesystem pollution)
- Edge cases covered (zero-byte files, missing files)

Instructions:
1. Edit `.spec-workflow/specs/filesystem-based-download-state/tasks.md`
2. Change this task status from `[ ]` to `[-]`
3. Add module declaration to lib.rs
4. Add test module to download_state.rs
5. Run `cargo test` to verify all tests pass
6. Change task status from `[-]` to `[x]`
```

---

## Task 3: Modify get_all_courses to Compute Download State

**Status**: `[x]`

**Files**:
- `apps/ocw-offline/src-tauri/src/lib.rs` (modify existing command)

**Description**:
Modify the `get_all_courses` Tauri command to compute the `downloaded` field from filesystem state instead of using the database value. This ensures the frontend always receives accurate download state based on actual file existence.

**Changes**:
1. Import `download_state` module at top of file
2. Modify `get_all_courses` command to add state computation loop
3. Extract course slug from URL for each course
4. Call `download_state::is_course_downloaded()` for each course
5. Set `course.downloaded` field with computed value
6. Keep all other logic unchanged

**Acceptance Criteria**:
- [x] `download_state` module imported
- [x] `get_all_courses` command loops through courses after database query
- [x] Slug extracted from `course.url` using existing pattern
- [x] `course.downloaded` set from `is_course_downloaded_fs()` result
- [x] Command still returns `Vec<db::Course>`
- [x] Command compiles and works correctly
- [x] Downloaded courses show as downloaded, others as not downloaded
- [x] BONUS: Also updated `load_cached_courses` for consistency

**Priority**: P0 (Critical)

**Requirements Implemented**: REQ-1, REQ-5

---

**_Prompt**:
```
Implement the task for spec filesystem-based-download-state. First read the spec workflow guide, then implement the task:

Role: You are a Tauri backend engineer expert in IPC command development and state management.

Task: Modify get_all_courses Tauri command to compute download state from filesystem following requirements REQ-1 and REQ-5.

Context:
- Read `design.md` section "Component 3: Modified Tauri Commands"
- Existing command at `apps/ocw-offline/src-tauri/src/lib.rs` (lines 44-54)
- Need to compute `downloaded` field for each course before returning

Changes Required:
1. Add import at top of `lib.rs` (after line 6):
   ```rust
   use crate::download_state;
   ```

2. Modify `get_all_courses` command (around line 44):
   ```rust
   #[tauri::command]
   async fn get_all_courses(state: State<'_, AppState>) -> Result<Vec<db::Course>, String> {
       let pool_guard = state.db_pool.lock().await;
       let pool = pool_guard.as_ref().ok_or("Database not initialized")?;

       // Query courses from database
       let mut courses = db::get_all_courses(pool)
           .await
           .map_err(|e| e.to_string())?;

       // Get storage path
       let storage_path = state.storage_path.lock().await.clone();

       // Compute downloaded state from filesystem for each course
       for course in &mut courses {
           // Extract slug from URL
           let slug = course.url
               .trim_end_matches('/')
               .split('/')
               .last()
               .unwrap_or("unknown");

           // Check filesystem for download state
           course.downloaded = download_state::is_course_downloaded(&storage_path, slug);
       }

       Ok(courses)
   }
   ```

Restrictions:
- Do NOT modify database query logic
- Do NOT modify return type
- Must use existing slug extraction pattern (from line 66-70)
- Must use AppState for storage_path access
- Error handling must remain consistent

_Leverage:
- Existing `get_all_courses` command structure (line 44-54)
- Slug extraction pattern from `download_course` command (line 66-70)
- AppState access pattern

_Requirements: REQ-1 (Course State Detection), REQ-5 (Frontend Integration)

Success Criteria:
- Command compiles without errors
- Courses with existing ZIP files show `downloaded: true`
- Courses without ZIP files show `downloaded: false`
- No changes to database query
- Frontend receives accurate download state
- Command performance is acceptable (< 100ms for 100 courses)

Instructions:
1. Edit `.spec-workflow/specs/filesystem-based-download-state/tasks.md`
2. Change this task status from `[ ]` to `[-]`
3. Add import and modify get_all_courses command
4. Test with `cargo build` in src-tauri directory
5. Manually test that courses show correct download state
6. Change task status from `[-]` to `[x]`
```

---

## Task 4: Modify get_course_videos to Compute Download State

**Status**: `[x]`

**Files**:
- `apps/ocw-offline/src-tauri/src/lib.rs` (modify existing command)

**Description**:
Modify the `get_course_videos` Tauri command to compute the `downloaded` field for videos from filesystem state instead of using the database value. This ensures video download state is always accurate based on actual file existence.

**Changes**:
1. Modify `get_course_videos` command to add state computation loop
2. For each video, check if `file_path` is set
3. If `file_path` exists, call `download_state::is_video_downloaded()`
4. Set `video.downloaded` field with computed value
5. If no `file_path`, set `downloaded = false`

**Acceptance Criteria**:
- [x] `get_course_videos` command loops through videos after database query
- [x] Check `file_path.is_some()` before filesystem check
- [x] `video.downloaded` set from `is_video_downloaded_fs()` result
- [x] Videos without `file_path` show `downloaded: false`
- [x] Command still returns `Vec<db::CourseContent>`
- [x] Command compiles and works correctly

**Priority**: P0 (Critical)

**Requirements Implemented**: REQ-2, REQ-5

---

**_Prompt**:
```
Implement the task for spec filesystem-based-download-state. First read the spec workflow guide, then implement the task:

Role: You are a Tauri backend engineer expert in IPC command development and filesystem operations.

Task: Modify get_course_videos Tauri command to compute video download state from filesystem following requirements REQ-2 and REQ-5.

Context:
- Read `design.md` section "Component 3: Modified Tauri Commands"
- Existing command at `apps/ocw-offline/src-tauri/src/lib.rs` (lines 297-310)
- Need to compute `downloaded` field for each video before returning

Changes Required:
1. Modify `get_course_videos` command (around line 297):
   ```rust
   #[tauri::command]
   async fn get_course_videos(
       state: State<'_, AppState>,
       course_id: i64,
   ) -> Result<Vec<db::CourseContent>, String> {
       let pool_guard = state.db_pool.lock().await;
       let pool = pool_guard.as_ref().ok_or("Database not initialized")?;

       let mut videos = db::get_course_videos(pool, course_id)
           .await
           .map_err(|e| e.to_string())?;

       // Compute downloaded state from filesystem
       for video in &mut videos {
           if let Some(ref file_path) = video.file_path {
               video.downloaded = download_state::is_video_downloaded(std::path::Path::new(file_path));
           } else {
               video.downloaded = false;
           }
       }

       Ok(videos)
   }
   ```

Restrictions:
- Do NOT modify database query logic
- Do NOT modify return type
- Must handle `Option<String>` for `file_path`
- Must use `std::path::Path::new()` to convert string to Path
- Error handling must remain consistent

_Leverage:
- Existing `get_course_videos` command structure (line 297-310)
- Option handling patterns from Rust

_Requirements: REQ-2 (Video State Detection), REQ-5 (Frontend Integration)

Success Criteria:
- Command compiles without errors
- Videos with existing files show `downloaded: true`
- Videos without files or without `file_path` show `downloaded: false`
- No changes to database query
- Frontend receives accurate video download state

Instructions:
1. Edit `.spec-workflow/specs/filesystem-based-download-state/tasks.md`
2. Change this task status from `[ ]` to `[-]`
3. Modify get_course_videos command
4. Test with `cargo build` in src-tauri directory
5. Manually test that videos show correct download state
6. Change task status from `[-]` to `[x]`
```

---

## Task 5: Remove Database State Updates from download_course

**Status**: `[x]`

**Files**:
- `apps/ocw-offline/src-tauri/src/lib.rs` (modify existing command)
- `apps/ocw-offline/src-tauri/src/db.rs` (deprecate function)

**Description**:
Remove the call to `mark_course_downloaded()` from the `download_course` command since the filesystem is now the source of truth. Mark the database function as deprecated for backward compatibility.

**Changes**:
1. Remove lines 82-92 from `download_course` command (the `mark_course_downloaded` call)
2. Add `#[deprecated]` attribute to `mark_course_downloaded()` function in `db.rs`
3. Modify `mark_course_downloaded()` to only update `download_path`, not `downloaded` flag
4. Add deprecation note in doc comments

**Acceptance Criteria**:
- [x] `mark_course_downloaded()` call removed from `download_course` command
- [x] `download_course` still downloads files correctly
- [x] `#[deprecated]` attribute added to `mark_course_downloaded()` in db.rs
- [x] Function still updates `download_path` field (metadata)
- [x] Function does NOT update `downloaded` field
- [x] Code compiles successfully (no breaking changes)

**Priority**: P0 (Critical)

**Requirements Implemented**: REQ-3, REQ-6

---

**_Prompt**:
```
Implement the task for spec filesystem-based-download-state. First read the spec workflow guide, then implement the task:

Role: You are a Rust backend engineer expert in code refactoring and deprecation strategies.

Task: Remove database state updates from download operations following requirements REQ-3 and REQ-6.

Context:
- Read `design.md` section "Component 2: Modified Database Module"
- Existing download command at `apps/ocw-offline/src-tauri/src/lib.rs` (lines 56-95)
- Existing database function at `apps/ocw-offline/src-tauri/src/db.rs` (lines 119-140)

Changes Required:
1. Modify `apps/ocw-offline/src-tauri/src/lib.rs`:
   - Remove lines 82-92 (entire database update block):
     ```rust
     // REMOVE THIS BLOCK:
     // Mark course as downloaded in database
     let pool_guard = state.db_pool.lock().await;
     if let Some(pool) = pool_guard.as_ref() {
         db::mark_course_downloaded(
             pool,
             &course_url,
             &destination.to_string_lossy()
         )
         .await
         .map_err(|e| format!("Failed to update database: {}", e))?;
     }
     ```

2. Modify `apps/ocw-offline/src-tauri/src/db.rs` (around line 119):
   ```rust
   /// Mark a course as downloaded (DEPRECATED - use filesystem-based state detection)
   #[deprecated(note = "Use filesystem-based state detection instead. Function only updates download_path metadata.")]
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
   ```

Restrictions:
- Do NOT remove the database function (keep for backward compatibility)
- Do NOT modify the file download logic
- Must still update `download_path` field (metadata)
- Must NOT update `downloaded` field

_Leverage:
- Existing `download_course` command structure
- Existing database update patterns

_Requirements: REQ-3 (Deprecate Database Fields), REQ-6 (Remove State Update Logic)

Success Criteria:
- `download_course` command works without database update
- Files are still downloaded correctly
- `mark_course_downloaded` marked as deprecated
- Function only updates `download_path`, not `downloaded`
- No breaking changes to existing code
- Compilation succeeds

Instructions:
1. Edit `.spec-workflow/specs/filesystem-based-download-state/tasks.md`
2. Change this task status from `[ ]` to `[-]`
3. Remove database update call from download_course
4. Add deprecation to mark_course_downloaded function
5. Test with `cargo build` in src-tauri directory
6. Verify downloads still work correctly
7. Change task status from `[-]` to `[x]`
```

---

## Task 6: Remove Database State Updates from download_course_videos

**Status**: `[x]`

**Files**:
- `apps/ocw-offline/src-tauri/src/lib.rs` (modify existing command)
- `apps/ocw-offline/src-tauri/src/db.rs` (deprecate function)

**Description**:
Remove calls to `update_video_download_status()` from the `download_course_videos` command since the filesystem is now the source of truth. Mark the database function as deprecated.

**Changes**:
1. Remove lines 264-283 from `download_course_videos` command (the database update loop)
2. Add `#[deprecated]` attribute to `update_video_download_status()` in `db.rs`
3. Modify function to only update `file_path` and `size_bytes`, not `downloaded` flag
4. Simplify success message (no database updates)

**Acceptance Criteria**:
- [x] Database update loop removed from `download_course_videos`
- [x] Videos still download correctly
- [x] `#[deprecated]` attribute added to `update_video_download_status()`
- [x] Function only updates `file_path` and `size_bytes` metadata
- [x] Function does NOT update `downloaded` field
- [x] Success message simplified (no database operations)

**Priority**: P0 (Critical)

**Requirements Implemented**: REQ-3, REQ-6

---

**_Prompt**:
```
Implement the task for spec filesystem-based-download-state. First read the spec workflow guide, then implement the task:

Role: You are a Rust backend engineer expert in async programming and code refactoring.

Task: Remove database state updates from video download operations following requirements REQ-3 and REQ-6.

Context:
- Read `design.md` section "Component 2: Modified Database Module"
- Existing video download command at `apps/ocw-offline/src-tauri/src/lib.rs` (lines 202-294)
- Existing database function at `apps/ocw-offline/src-tauri/src/db.rs` (lines 334-360)

Changes Required:
1. Modify `apps/ocw-offline/src-tauri/src/lib.rs` (around line 264):
   - Remove the entire database update loop (lines 264-283)
   - Simplify to just count successes and return message:
     ```rust
     let success_count = results.iter().filter(|r| r.success).count();
     let failed_count = results.len() - success_count;

     Ok(format!(
         "Downloaded {} of {} videos ({} failed)",
         success_count,
         results.len(),
         failed_count
     ))
     ```

2. Modify `apps/ocw-offline/src-tauri/src/db.rs` (around line 334):
   ```rust
   /// Update video download status (DEPRECATED - use filesystem-based state detection)
   #[deprecated(note = "Use filesystem-based state detection instead. Function only updates file_path and size_bytes metadata.")]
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
   ```

Restrictions:
- Do NOT remove the database function (keep for backward compatibility)
- Do NOT modify the video download logic
- Must NOT update `downloaded` field
- Can still update `file_path` and `size_bytes` (metadata)

_Leverage:
- Existing `download_course_videos` command structure
- Result counting pattern

_Requirements: REQ-3 (Deprecate Database Fields), REQ-6 (Remove State Update Logic)

Success Criteria:
- `download_course_videos` command works without database updates
- Videos are still downloaded correctly
- `update_video_download_status` marked as deprecated
- Function only updates metadata, not `downloaded` flag
- Success message accurate
- Compilation succeeds

Instructions:
1. Edit `.spec-workflow/specs/filesystem-based-download-state/tasks.md`
2. Change this task status from `[ ]` to `[-]`
3. Remove database update loop from download_course_videos
4. Add deprecation to update_video_download_status function
5. Test with `cargo build` in src-tauri directory
6. Verify video downloads still work correctly
7. Change task status from `[-]` to `[x]`
```

---

## Task 7: Add Integration Tests

**Status**: `[x]`

**Files**:
- `apps/ocw-offline/src-tauri/src/lib.rs` (add test module)

**Description**:
Add integration tests that verify the complete flow: database query → filesystem state computation → accurate download state returned to frontend.

**Changes**:
1. Add `#[cfg(test)]` test module to `lib.rs`
2. Test `get_all_courses` computes state correctly
3. Test courses with files show as downloaded
4. Test courses without files show as not downloaded
5. Test `download_course` doesn't update database
6. Use in-memory database for tests

**Acceptance Criteria**:
- [x] At least 3 integration tests implemented (6 tests added)
- [x] Tests verify filesystem state detection works end-to-end
- [x] Tests use temporary directories and in-memory database
- [x] All tests pass with `cargo test` (50/50 tests passed)
- [x] Tests are isolated and don't interfere with each other

**Priority**: P1 (High)

**Requirements Implemented**: REQ-1, REQ-2, REQ-5, REQ-8

---

**_Prompt**:
```
Implement the task for spec filesystem-based-download-state. First read the spec workflow guide, then implement the task:

Role: You are a Rust integration testing engineer expert in async testing and Tauri command testing.

Task: Add integration tests for filesystem-based state detection following requirements REQ-1, REQ-2, REQ-5, and REQ-8.

Context:
- Read `design.md` section "Testing Strategy → Integration Testing"
- Reference existing test patterns from `apps/ocw-offline/src-tauri/src/db.rs` (lines 484+)
- Commands to test: `get_all_courses`, `download_course`, `get_course_videos`

Changes Required:
Add to `apps/ocw-offline/src-tauri/src/lib.rs` (at end of file):

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[tokio::test]
    async fn test_get_all_courses_computes_downloaded_state() {
        // Setup temp directory
        let temp_dir = TempDir::new().unwrap();
        let storage_path = temp_dir.path();
        let courses_dir = storage_path.join("courses");
        fs::create_dir_all(&courses_dir).unwrap();

        // Create database and insert test course
        let db_path = storage_path.join("test.db");
        let pool = db::init_db(db_path.to_str().unwrap()).await.unwrap();

        let courses = vec![db::CourseInfo {
            course_id: "6-001".to_string(),
            title: "Test Course".to_string(),
            department: "EECS".to_string(),
            level: "Undergraduate".to_string(),
            url: "https://ocw.mit.edu/courses/6-001/".to_string(),
            description: None,
        }];
        db::upsert_courses(&pool, &courses).await.unwrap();

        // Create ZIP file on filesystem
        fs::write(courses_dir.join("6-001.zip"), b"test content").unwrap();

        // Create AppState
        let state = AppState {
            db_pool: Mutex::new(Some(pool)),
            storage_path: Mutex::new(storage_path.to_path_buf()),
            download_controller: Arc::new(Mutex::new(None)),
        };

        // Call get_all_courses
        let result = get_all_courses(State::from(&state)).await.unwrap();

        // Verify: course shows as downloaded
        assert_eq!(result.len(), 1);
        assert!(result[0].downloaded, "Course should show as downloaded");
    }

    #[tokio::test]
    async fn test_course_without_file_shows_not_downloaded() {
        // Similar setup but DON'T create ZIP file
        // Verify: course shows as NOT downloaded
    }

    // Add more tests...
}
```

Restrictions:
- Must use `tempfile::TempDir` for all filesystem tests
- Must use in-memory or temp database
- Tests MUST be isolated (no shared state)
- Must use `#[tokio::test]` for async tests

_Leverage:
- Test patterns from `db.rs::tests` module
- AppState initialization pattern
- Tauri State handling

_Requirements: REQ-1, REQ-2, REQ-5 (Frontend Integration), REQ-8 (Migration)

Success Criteria:
- At least 3 comprehensive integration tests
- All tests pass with `cargo test`
- Tests verify end-to-end functionality
- Tests use temporary resources (clean up automatically)
- Tests verify both success and failure scenarios

Instructions:
1. Edit `.spec-workflow/specs/filesystem-based-download-state/tasks.md`
2. Change this task status from `[ ]` to `[-]`
3. Add test module to lib.rs
4. Implement at least 3 integration tests
5. Run `cargo test` to verify all tests pass
6. Change task status from `[-]` to `[x]`
```

---

## Task 8: Documentation and Cleanup

**Status**: `[x]`

**Files**:
- `apps/ocw-offline/src-tauri/src/download_state.rs` (add doc comments)
- `apps/ocw-offline/src-tauri/src/db.rs` (add deprecation notes)
- `apps/ocw-offline/src-tauri/src/lib.rs` (add comments)

**Description**:
Add comprehensive documentation to all modified functions explaining the filesystem-based approach, deprecation reasons, and migration notes.

**Changes**:
1. Add module-level doc comments to `download_state.rs`
2. Add detailed doc comments to all public functions
3. Update doc comments for deprecated database functions
4. Add comments in Tauri commands explaining state computation
5. Add inline comments for complex slug extraction logic

**Acceptance Criteria**:
- [x] All public functions have `///` doc comments with examples
- [x] Module has comprehensive module-level documentation explaining philosophy
- [x] Deprecated functions explain why and what to use instead
- [x] Code is well-commented and self-explanatory
- [x] Documentation explains the filesystem-based approach and benefits
- [x] `cargo doc` builds successfully without errors

**Priority**: P2 (Medium)

**Requirements Implemented**: NFR-2, NFR-4

---

**_Prompt**:
```
Implement the task for spec filesystem-based-download-state. First read the spec workflow guide, then implement the task:

Role: You are a technical documentation specialist expert in Rust documentation and code comments.

Task: Add comprehensive documentation for filesystem-based state detection following NFR-2 and NFR-4.

Context:
- Read `design.md` for full context on the architectural change
- Documentation should explain WHY filesystem-based detection is used
- Deprecation notes should guide developers to new approach

Changes Required:
1. Add to `apps/ocw-offline/src-tauri/src/download_state.rs` (at top):
   ```rust
   //! Filesystem-based download state detection
   //!
   //! This module provides helper functions to determine if courses and videos are downloaded
   //! by checking the filesystem rather than querying the database. This approach eliminates
   //! state synchronization issues and provides a self-healing system that always reflects
   //! actual file existence.
   //!
   //! ## Design Philosophy
   //!
   //! The filesystem is the single source of truth for download state. If files exist on disk,
   //! the content is downloaded; if not, it isn't. This removes the need for complex database
   //! state management and prevents desynchronization bugs.
   ```

2. Add doc comments to each function:
   ```rust
   /// Check if a course is downloaded by verifying the ZIP file exists.
   ///
   /// Returns `true` if the course ZIP file exists at the expected path and has size > 0.
   /// Returns `false` if the file doesn't exist, has zero bytes, or if there's a filesystem error.
   ///
   /// # Arguments
   ///
   /// * `storage_path` - Root storage path (e.g., `~/.ocw-offline`)
   /// * `course_slug` - Course identifier from URL (e.g., `6-001`)
   ///
   /// # Examples
   ///
   /// ```
   /// use std::path::Path;
   /// let storage = Path::new("/home/user/.ocw-offline");
   /// let is_downloaded = is_course_downloaded(storage, "6-001");
   /// ```
   pub fn is_course_downloaded(storage_path: &Path, course_slug: &str) -> bool {
       // ...
   }
   ```

3. Update deprecated function docs in `db.rs`
4. Add inline comments in Tauri commands

Restrictions:
- Follow Rust documentation conventions (`///` for public, `//!` for module)
- Include examples where helpful
- Explain the "why" not just the "what"

_Leverage:
- Existing documentation patterns in codebase
- Rust documentation best practices

_Requirements: NFR-2 (Code Architecture), NFR-4 (Backward Compatibility)

Success Criteria:
- All public functions documented
- Module-level documentation explains approach
- Deprecated functions have clear migration notes
- Code is self-explanatory with good comments
- `cargo doc` generates useful documentation

Instructions:
1. Edit `.spec-workflow/specs/filesystem-based-download-state/tasks.md`
2. Change this task status from `[ ]` to `[-]`
3. Add documentation to all modified files
4. Run `cargo doc` to verify documentation
5. Review generated docs for clarity
6. Change task status from `[-]` to `[x]`
```

---

## Task Summary

**Total Tasks**: 8

**Estimated Effort**:
- Task 1 (Download State Module): 2 hours
- Task 2 (Module Declaration & Tests): 2 hours
- Task 3 (Modify get_all_courses): 1 hour
- Task 4 (Modify get_course_videos): 1 hour
- Task 5 (Remove Course DB Updates): 1 hour
- Task 6 (Remove Video DB Updates): 1 hour
- Task 7 (Integration Tests): 2 hours
- Task 8 (Documentation): 1 hour

**Total**: ~11 hours

**Dependencies**:
- Task 2 depends on Task 1 (needs module to add tests)
- Tasks 3-6 depend on Task 1 (need `download_state` module)
- Task 7 depends on Tasks 1-6 (integration tests need complete implementation)
- Task 8 can be done anytime after Task 1

**Implementation Order**:
1. Task 1: Download State Module (foundation)
2. Task 2: Module Declaration & Tests (verify foundation)
3. Task 3: Modify get_all_courses (frontend integration)
4. Task 4: Modify get_course_videos (video integration)
5. Task 5: Remove Course DB Updates (cleanup)
6. Task 6: Remove Video DB Updates (cleanup)
7. Task 7: Integration Tests (verify complete system)
8. Task 8: Documentation (finalize)

---

## Post-Implementation Checklist

After completing all tasks:

- [ ] All Rust code compiles: `cargo build` in src-tauri
- [ ] All Rust tests pass: `cargo test` in src-tauri
- [ ] Frontend still works (no TypeScript changes needed)
- [ ] Downloaded courses show as downloaded in UI
- [ ] Not-downloaded courses show as not-downloaded in UI
- [ ] Manual file deletion reflected in UI after refresh
- [ ] Manual file addition reflected in UI after refresh
- [ ] Database `downloaded` fields ignored (deprecated)
- [ ] No breaking changes to existing functionality
- [ ] Documentation is comprehensive and clear

---

## Notes

- No frontend changes required (backend computes state transparently)
- Database schema unchanged (backward compatible)
- Migration is seamless (no user action required)
- Rollback possible (deprecated fields still exist)
- Performance impact minimal (simple file existence checks)
- Future optimization: add caching if needed (Task 9, optional)
