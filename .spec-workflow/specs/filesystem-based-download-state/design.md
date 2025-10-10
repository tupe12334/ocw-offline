# Design: Filesystem-Based Download State Detection

## Overview

This design implements a fundamental architectural shift from database-tracked download state to filesystem-based state detection. The core principle is simple: **if the files exist on disk, the course/video is downloaded; if not, it isn't**. This eliminates state synchronization issues and provides a self-healing system that always reflects filesystem reality.

**Key Design Principles:**

1. **Single Source of Truth**: Filesystem is the authoritative source for download state
2. **Deprecation Over Deletion**: Keep `downloaded` fields in database schema but ignore them
3. **Centralized State Detection**: All filesystem checks go through helper functions in dedicated module
4. **Backward Compatibility**: Existing installations work without migration required
5. **Performance Optimized**: Caching and batch operations for responsive UI

## Steering Document Alignment

### Technical Standards (tech.md)

**Architecture Pattern**: Hybrid Desktop Application

- ✅ **Backend (Rust)**: Filesystem state detection logic in Rust for performance and safety
- ✅ **Frontend (React/TypeScript)**: Receives computed `downloaded` status via Tauri IPC
- ✅ **Tauri IPC**: Commands return courses with computed `downloaded` field
- ✅ **SQLite Database**: Stores course metadata but NOT download state

**Technology Stack Compliance**:

- **Rust std::fs**: For file existence checks and metadata retrieval
- **tokio::fs**: For async filesystem operations
- **sqlx + SQLite**: Database remains unchanged (fields deprecated, not removed)
- **No New Dependencies**: Uses only existing Rust standard library

### Project Structure (structure.md)

**New Files**:

```
apps/ocw-offline/src-tauri/src/
├── download_state.rs         # NEW: Filesystem-based state detection helpers
```

**Modified Files**:

```
apps/ocw-offline/src-tauri/src/
├── lib.rs                     # Modify: Compute `downloaded` in get_all_courses command
├── db.rs                      # Modify: Remove updates to `downloaded` field (keep reads for compatibility)
```

**Frontend Files** (no changes needed):

- Frontend continues to receive `Course` objects with `downloaded: boolean` field
- No TypeScript changes required (backend computes state transparently)

## Code Reuse Analysis

### Existing Components to Leverage

1. **`db.rs`**:
   - ✅ `Course` struct: Already has `download_path: Option<String>` field for storing location
   - ✅ `CourseContent` struct: Has `file_path: Option<String>` for video locations
   - ✅ `get_all_courses()`: Query courses, then compute state from filesystem
   - ✅ Schema remains unchanged: `downloaded` field stays in table (deprecated)

2. **`lib.rs`**:
   - ✅ `get_all_courses` command: Modify to compute `downloaded` before returning
   - ✅ `AppState`: Access `storage_path` for filesystem checks
   - ✅ Existing error handling patterns: `Result<T, String>` with `.map_err(|e| e.to_string())`

3. **Storage Path Convention**:
   - ✅ Courses stored at: `{storage_path}/courses/{course_slug}.zip`
   - ✅ Videos stored at: `{storage_path}/courses/{course_slug}/videos/{video_name}.mp4`
   - ✅ Consistent path construction across codebase

### Integration Points

**Database** (`db.rs`):

- **Keep**: `download_path` field for metadata (WHERE files are stored)
- **Deprecate**: `downloaded` field (no longer updated or relied upon)
- **Migration**: No schema changes needed (backward compatible)

**Tauri Commands** (`lib.rs`):

- **`get_all_courses`**: Compute `downloaded` field from filesystem before returning
- **`download_course`**: REMOVE call to `mark_course_downloaded()` (line 83-92)
- **`download_course_videos`**: REMOVE call to `update_video_download_status()` (line 268-276)

**Frontend**:

- **No changes needed**: Still receives `Course` objects with `downloaded: boolean`
- **Transparent**: Frontend doesn't know state is now computed from filesystem

## Architecture

### High-Level Architecture Diagram

```mermaid
graph TD
    subgraph "Frontend (React/TypeScript)"
        UI[Course Browser UI]
        FETCH[Fetch Courses Request]
    end

    subgraph "Tauri IPC Bridge"
        CMD[get_all_courses command]
    end

    subgraph "Backend (Rust)"
        subgraph "download_state.rs (NEW)"
            IS_COURSE[is_course_downloaded]
            IS_VIDEO[is_video_downloaded]
            GET_PATH[get_course_download_path]
            COMPUTE[compute_course_downloaded_state]
        end

        subgraph "db.rs (Modified)"
            GET_COURSES[get_all_courses]
            COURSE_STRUCT[Course struct]
        end

        subgraph "lib.rs (Modified)"
            GET_CMD[get_all_courses Tauri command]
        end
    end

    subgraph "Storage"
        DB[(SQLite DB<br/>courses table<br/>downloaded=DEPRECATED)]
        FS[("/storage/courses/<br/>{slug}.zip")]
    end

    UI -->|invoke| FETCH
    FETCH --> CMD
    CMD --> GET_CMD
    GET_CMD --> GET_COURSES
    GET_COURSES --> DB
    GET_COURSES -->|Query courses| COURSE_STRUCT
    GET_CMD -->|For each course| COMPUTE
    COMPUTE --> IS_COURSE
    IS_COURSE -->|Check file| FS
    IS_COURSE -->|bool| COMPUTE
    COMPUTE -->|Set downloaded field| GET_CMD
    GET_CMD -->|Vec<Course>| CMD
    CMD --> UI
```

### Modular Design Principles

**Single File Responsibility**:

- `download_state.rs`: ONLY filesystem state detection logic (no database, no download logic)
- `db.rs`: ONLY database operations (no filesystem checks, deprecated `downloaded` updates)
- `lib.rs`: ONLY Tauri command orchestration (calls helpers, no direct filesystem access)

**Component Isolation**:

- State detection logic is fully decoupled from download operations
- Database module doesn't care about filesystem
- Filesystem module doesn't care about database
- All components communicate through clear interfaces

**Service Layer Separation**:

- **Data Access**: `db.rs` queries database for course metadata
- **Business Logic**: `download_state.rs` computes state from filesystem
- **Presentation**: `lib.rs` combines data + state for frontend

## Components and Interfaces

### Component 1: Filesystem State Detection Module (`download_state.rs`)

**Purpose**: Centralized module for all filesystem-based download state detection

**Public Interface**:

```rust
use std::path::{Path, PathBuf};
use anyhow::Result;

/// Determine if a course is downloaded by checking if ZIP file exists
pub fn is_course_downloaded(storage_path: &Path, course_slug: &str) -> bool {
    let zip_path = get_course_download_path(storage_path, course_slug);
    zip_path.exists() && zip_path.metadata().map(|m| m.len() > 0).unwrap_or(false)
}

/// Determine if a video is downloaded by checking if MP4 file exists
pub fn is_video_downloaded(file_path: &Path) -> bool {
    file_path.exists() && file_path.metadata().map(|m| m.len() > 0).unwrap_or(false)
}

/// Get the expected download path for a course ZIP file
pub fn get_course_download_path(storage_path: &Path, course_slug: &str) -> PathBuf {
    storage_path.join("courses").join(format!("{}.zip", course_slug))
}

/// Get download completeness state for a course
pub enum DownloadState {
    Complete,   // All expected files present
    Partial,    // Some files present, some missing
    None,       // No files present
}

pub fn get_download_completeness(course_path: &Path) -> DownloadState {
    // For now, simplified: check if ZIP exists
    // Future: check for extracted files, videos, etc.
    if course_path.exists() {
        DownloadState::Complete
    } else {
        DownloadState::None
    }
}

/// Batch check download state for multiple courses (performance optimization)
pub fn batch_check_courses_downloaded(
    storage_path: &Path,
    course_slugs: &[String],
) -> Vec<bool> {
    course_slugs
        .iter()
        .map(|slug| is_course_downloaded(storage_path, slug))
        .collect()
}
```

**Dependencies**:

- `std::path::{Path, PathBuf}` for path operations
- `std::fs` for file existence checks
- `anyhow::Result` for error handling

**Reuses**:

- Existing path conventions from `lib.rs::download_course()` (line 72-76)
- Storage path structure already defined in codebase

**Implementation Details**:

1. **File Existence Check**: Use `path.exists()` for fast boolean check
2. **Size Validation**: Check `metadata().len() > 0` to detect incomplete/failed downloads
3. **Symlink Handling**: `exists()` follows symlinks automatically
4. **Error Handling**: Return `false` on any filesystem error (safe default)
5. **No Caching Yet**: First iteration uses direct filesystem checks (add caching in future)

---

### Component 2: Modified Database Module (`db.rs`)

**Purpose**: Keep database operations but deprecate `downloaded` field updates

**Public Interface Changes**:

```rust
// EXISTING - Keep as-is
pub async fn get_all_courses(pool: &SqlitePool) -> Result<Vec<Course>> {
    let courses = sqlx::query_as::<_, Course>("SELECT * FROM courses")
        .fetch_all(pool)
        .await?;

    Ok(courses)
}

// DEPRECATED - Remove calls to this function
// pub async fn mark_course_downloaded(...) { ... }
// Keep function for backward compatibility but mark as deprecated
#[deprecated(note = "Use filesystem-based state detection instead")]
pub async fn mark_course_downloaded(
    pool: &SqlitePool,
    course_url: &str,
    download_path: &str,
) -> Result<()> {
    // Still update download_path (metadata) but NOT downloaded flag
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

// DEPRECATED - Remove calls to this function
#[deprecated(note = "Use filesystem-based state detection instead")]
pub async fn update_video_download_status(
    pool: &SqlitePool,
    course_id: i64,
    youtube_id: &str,
    file_path: &Path,
    file_size: u64,
) -> Result<()> {
    let youtube_url = format!("https://www.youtube.com/watch?v={}", youtube_id);

    // Still update file_path and size_bytes (metadata) but NOT downloaded flag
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

**Dependencies**:

- No new dependencies
- Keep existing sqlx, serde, FromRow

**Reuses**:

- Existing `Course` and `CourseContent` structs (no modifications)
- Existing query patterns

**Changes**:

- `mark_course_downloaded()`: Remove `downloaded = true` from UPDATE query
- `update_video_download_status()`: Remove `downloaded = true` from UPDATE query
- Add `#[deprecated]` attributes to guide developers

---

### Component 3: Modified Tauri Commands (`lib.rs`)

**Purpose**: Compute `downloaded` state from filesystem before returning courses to frontend

**Modified Commands**:

```rust
use crate::download_state;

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

#[tauri::command]
async fn download_course(
    state: State<'_, AppState>,
    course_url: String,
) -> Result<String, String> {
    let storage_path = state.storage_path.lock().await.clone();
    let courses_dir = storage_path.join("courses");
    std::fs::create_dir_all(&courses_dir).map_err(|e| e.to_string())?;

    let slug = course_url
        .trim_end_matches('/')
        .split('/')
        .last()
        .unwrap_or("unknown");

    let download_url = format!("https://ocw.mit.edu/courses/{}/{}.zip", slug, slug);
    let destination = courses_dir.join(format!("{}.zip", slug));

    downloader::download_file(&download_url, &destination, None::<fn(downloader::DownloadProgress)>)
        .await
        .map_err(|e| format!("Download failed: {}", e))?;

    // REMOVED: mark_course_downloaded() call
    // Files on disk are now the source of truth

    Ok(format!("Course downloaded to: {}", destination.display()))
}

#[tauri::command]
async fn download_course_videos(
    state: State<'_, AppState>,
    course_id: i64,
    course_slug: String,
) -> Result<String, String> {
    // ... existing code up to line 262 ...

    let results = manager
        .download_videos_batch(videos, &video_dir, 2, progress_tx)
        .await
        .map_err(|e| e.to_string())?;

    // REMOVED: update_video_download_status() calls
    // Files on disk are now the source of truth

    let success_count = results.iter().filter(|r| r.success).count();
    let failed_count = results.len() - success_count;

    Ok(format!(
        "Downloaded {} of {} videos ({} failed)",
        success_count,
        results.len(),
        failed_count
    ))
}

// NEW COMMAND: Get course videos with computed download state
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
            video.downloaded = download_state::is_video_downloaded(Path::new(file_path));
        } else {
            video.downloaded = false;
        }
    }

    Ok(videos)
}
```

**Dependencies**:

- Import `crate::download_state`
- Use existing `State`, `Mutex` patterns

**Reuses**:

- Existing command patterns from `lib.rs`
- Existing error handling with `.map_err(|e| e.to_string())`
- AppState for storage_path access

**Changes**:

- `get_all_courses`: Add loop to compute `downloaded` for each course
- `download_course`: Remove `mark_course_downloaded()` call
- `download_course_videos`: Remove `update_video_download_status()` calls
- `get_course_videos`: Add loop to compute `downloaded` for each video

## Data Models

### Course (Existing - No Changes to Struct)

```rust
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Course {
    pub id: i64,
    pub course_id: String,
    pub title: String,
    pub department: String,
    pub level: String,
    pub url: String,
    pub description: Option<String>,
    pub downloaded: bool,              // FIELD STILL EXISTS (computed from filesystem)
    pub download_path: Option<String>, // KEEP: Stores metadata about WHERE files are
    pub created_at: String,
}
```

**Changes**:

- ❌ NO struct changes
- ✅ `downloaded` field populated from filesystem checks (not database)
- ✅ `download_path` still stores file location metadata

### CourseContent (Existing - No Changes to Struct)

```rust
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct CourseContent {
    pub id: i64,
    pub course_id: i64,
    pub content_type: String,
    pub title: String,
    pub url: String,
    pub file_path: Option<String>,
    pub downloaded: bool,      // FIELD STILL EXISTS (computed from filesystem)
    pub size_bytes: Option<i64>,
}
```

**Changes**:

- ❌ NO struct changes
- ✅ `downloaded` field populated from filesystem checks (not database)
- ✅ `file_path` still stores file location metadata

### DownloadState (New Enum)

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DownloadState {
    Complete,   // All expected files present and valid
    Partial,    // Some files present, some missing
    None,       // No files present
}
```

**Usage**: For advanced download status (future enhancement)

## Error Handling

### Error Scenarios

#### 1. Filesystem Permission Error

- **Detection**: `path.exists()` or `metadata()` fails with permission denied
- **Handling**:
  - Log warning to console
  - Return `false` (safe default: show as "not downloaded")
  - Don't crash or show error to user
- **User Impact**:
  - Course shows as "not downloaded" even if files might exist
  - User can attempt download (will fail with clearer error)

#### 2. Network Drive Disconnected

- **Detection**: `path.exists()` hangs or times out
- **Handling**:
  - Use timeout (100ms) for filesystem checks
  - Return `false` on timeout
  - Consider caching results to avoid repeated slow checks
- **User Impact**:
  - Courses on disconnected drives show as "not downloaded"
  - User sees no error until they try to access files

#### 3. Corrupted/Zero-Byte Files

- **Detection**: `metadata().len() == 0`
- **Handling**:
  - Treat as "not downloaded"
  - User can re-download to overwrite
- **User Impact**:
  - Corrupted downloads show as "not downloaded"
  - Re-download fixes the issue

#### 4. Database Contains Invalid Slug

- **Detection**: URL parsing fails, slug extraction returns None
- **Handling**:
  - Use fallback slug "unknown"
  - Check for "unknown.zip" (will likely not exist)
  - Return false
- **User Impact**:
  - Course shows as "not downloaded"
  - Download might fail due to invalid URL

#### 5. Symlink to External Drive

- **Detection**: `exists()` follows symlink
- **Handling**:
  - Works automatically (no special handling needed)
  - If symlink target is unavailable, `exists()` returns false
- **User Impact**:
  - Transparent: works as expected
  - If external drive unmounted, shows as "not downloaded"

## Testing Strategy

### Unit Testing

**File**: `download_state.rs`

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

        // Create a course ZIP file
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

        // Create empty file
        let zip_path = courses_dir.join("6-001.zip");
        fs::write(&zip_path, b"").unwrap();

        assert!(!is_course_downloaded(storage_path, "6-001"));
    }

    #[test]
    fn test_is_video_downloaded() {
        let temp_dir = TempDir::new().unwrap();
        let video_path = temp_dir.path().join("lecture-01.mp4");
        fs::write(&video_path, b"fake video content").unwrap();

        assert!(is_video_downloaded(&video_path));
    }

    #[test]
    fn test_get_course_download_path() {
        let storage_path = Path::new("/home/user/.ocw-offline");
        let path = get_course_download_path(storage_path, "6-001");

        assert_eq!(
            path,
            PathBuf::from("/home/user/.ocw-offline/courses/6-001.zip")
        );
    }

    #[test]
    fn test_batch_check_courses() {
        let temp_dir = TempDir::new().unwrap();
        let storage_path = temp_dir.path();
        let courses_dir = storage_path.join("courses");
        fs::create_dir_all(&courses_dir).unwrap();

        // Create one course, leave one missing
        fs::write(courses_dir.join("6-001.zip"), b"content").unwrap();

        let slugs = vec!["6-001".to_string(), "6-002".to_string()];
        let results = batch_check_courses_downloaded(storage_path, &slugs);

        assert_eq!(results, vec![true, false]);
    }
}
```

### Integration Testing

**File**: `lib.rs` (add to existing tests)

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_get_all_courses_computes_downloaded_state() {
        // Setup: Create test database, insert course
        // Setup: Create file on filesystem
        // Call: get_all_courses
        // Verify: downloaded field is true
    }

    #[tokio::test]
    async fn test_download_course_no_database_update() {
        // Setup: Mock download
        // Call: download_course
        // Verify: File exists on filesystem
        // Verify: Database downloaded field NOT updated (still false)
    }
}
```

### End-to-End Testing

**Scenario 1**: Fresh Install

1. Launch app with no downloaded courses
2. Browse courses - all show "not downloaded"
3. Download one course
4. Refresh courses list
5. Verify downloaded course shows "downloaded" (filesystem check)

**Scenario 2**: Manual File Deletion

1. Download a course (shows as downloaded)
2. Manually delete ZIP file from filesystem
3. Refresh courses list
4. Verify course shows "not downloaded"
5. Download again - works correctly

**Scenario 3**: Manual File Addition

1. Manually copy course ZIP to `{storage}/courses/`
2. Refresh courses list
3. Verify course shows "downloaded" despite database saying false

**Scenario 4**: Database Reset

1. Download several courses
2. Delete database file
3. Restart app (creates fresh database)
4. Load courses
5. Verify all downloaded courses still show as "downloaded"

## Migration Strategy

### Backward Compatibility

**No Database Migration Required**:

- Database schema unchanged (`downloaded` field remains)
- Old fields kept for rollback capability
- No data loss on upgrade

**Rollback Support**:

- If user downgrades to previous version:
  - `downloaded` fields still exist in database
  - Old code continues to work
  - Downloaded courses may show incorrect state until old code updates DB

**Upgrade Process**:

1. User upgrades to new version
2. Code starts ignoring database `downloaded` field
3. Code starts checking filesystem instead
4. Existing `download_path` fields guide filesystem checks
5. No user action required

### Future Cleanup

**Optional Migration (v2.0+)**:

```rust
// Future migration to actually remove deprecated fields
pub async fn migrate_db_v4(pool: &SqlitePool) -> Result<()> {
    // Drop deprecated downloaded column
    // WARNING: Only after several versions with deprecated field
    sqlx::query("ALTER TABLE courses DROP COLUMN downloaded")
        .execute(pool)
        .await
        .ok(); // Ignore if column doesn't exist

    sqlx::query("ALTER TABLE course_content DROP COLUMN downloaded")
        .execute(pool)
        .await
        .ok();

    Ok(())
}
```

**Timeline**: Earliest 6+ months after this feature ships

## Performance Optimizations

### 1. Batch Filesystem Checks

**Problem**: Checking 1000+ courses one-by-one is slow

**Solution**: Batch check with single function call

```rust
let storage_path = state.storage_path.lock().await.clone();
let slugs: Vec<String> = courses.iter()
    .map(|c| extract_slug(&c.url))
    .collect();

let downloaded_states = download_state::batch_check_courses_downloaded(&storage_path, &slugs);

for (course, downloaded) in courses.iter_mut().zip(downloaded_states.iter()) {
    course.downloaded = *downloaded;
}
```

**Benefit**: Single lock, single iteration, parallel-friendly

### 2. Caching (Future Enhancement)

**Problem**: Repeated filesystem checks waste I/O

**Solution**: Cache results for 1 second

```rust
use std::sync::Mutex;
use std::time::{Instant, Duration};
use std::collections::HashMap;

lazy_static! {
    static ref STATE_CACHE: Mutex<HashMap<String, (bool, Instant)>> = Mutex::new(HashMap::new());
}

pub fn is_course_downloaded_cached(storage_path: &Path, course_slug: &str) -> bool {
    let cache_key = format!("{}:{}", storage_path.display(), course_slug);

    // Check cache
    if let Ok(cache) = STATE_CACHE.lock() {
        if let Some((state, timestamp)) = cache.get(&cache_key) {
            if timestamp.elapsed() < Duration::from_secs(1) {
                return *state;
            }
        }
    }

    // Cache miss or expired - check filesystem
    let state = is_course_downloaded(storage_path, course_slug);

    // Update cache
    if let Ok(mut cache) = STATE_CACHE.lock() {
        cache.insert(cache_key, (state, Instant::now()));
    }

    state
}
```

**Benefit**: Reduces I/O by 90%+ for rapid successive checks

### 3. Async Filesystem Checks (Future)

**Problem**: Blocking I/O on large directories

**Solution**: Use `tokio::fs` for async operations

```rust
pub async fn is_course_downloaded_async(storage_path: &Path, course_slug: &str) -> bool {
    let zip_path = get_course_download_path(storage_path, course_slug);

    match tokio::fs::metadata(&zip_path).await {
        Ok(metadata) => metadata.len() > 0,
        Err(_) => false,
    }
}
```

**Benefit**: Non-blocking UI for network drives

## Security Considerations

### 1. Path Traversal Prevention

**Risk**: Malicious course slug like `../../etc/passwd`

**Mitigation**: Validate slug format

```rust
fn sanitize_slug(slug: &str) -> String {
    slug.chars()
        .filter(|c| c.is_alphanumeric() || *c == '-' || *c == '_')
        .collect()
}

pub fn is_course_downloaded(storage_path: &Path, course_slug: &str) -> bool {
    let safe_slug = sanitize_slug(course_slug);
    let zip_path = get_course_download_path(storage_path, &safe_slug);

    // Verify path is still within storage_path
    if !zip_path.starts_with(storage_path) {
        return false;
    }

    zip_path.exists() && zip_path.metadata().map(|m| m.len() > 0).unwrap_or(false)
}
```

### 2. Symlink Safety

**Risk**: Symlink escapes storage directory

**Mitigation**: Check canonical path

```rust
pub fn is_course_downloaded_safe(storage_path: &Path, course_slug: &str) -> bool {
    let zip_path = get_course_download_path(storage_path, course_slug);

    // Resolve symlinks to canonical path
    if let Ok(canonical) = zip_path.canonicalize() {
        if !canonical.starts_with(storage_path.canonicalize().unwrap_or(storage_path.to_path_buf())) {
            return false; // Symlink escapes storage dir
        }
        canonical.exists() && canonical.metadata().map(|m| m.len() > 0).unwrap_or(false)
    } else {
        false
    }
}
```

## Summary

This design fundamentally simplifies download state management by:

1. ✅ **Eliminating state desynchronization** - filesystem is always correct
2. ✅ **Reducing code complexity** - no database state updates
3. ✅ **Self-healing system** - detects manual file changes
4. ✅ **Backward compatible** - no migration required
5. ✅ **Performance optimized** - batch checks and caching
6. ✅ **Secure** - path validation and sanitization

The implementation is straightforward: create `download_state.rs` with helper functions, modify `get_all_courses` to compute state, and remove database update calls from download operations.
