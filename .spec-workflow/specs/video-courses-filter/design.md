# Design Document: Video Courses Filter

## Overview

This design implements a filtering mechanism for the MIT OCW Offline course browser to display only courses that contain video lectures. The feature extends the existing filtering system (level, department, search, downloaded) with video availability detection, caching, and UI controls.

**Key Design Principles:**

1. **Leverage Existing Infrastructure**: Reuse `detect_course_videos` command and filter UI patterns
2. **Minimal Database Changes**: Add single `has_videos` boolean column to existing courses table
3. **Non-Blocking**: Video detection runs in background without blocking user interactions
4. **Progressive Enhancement**: Unknown video status doesn't prevent course browsing
5. **Performance**: Cache video availability to avoid repeated API calls

## Steering Document Alignment

### Technical Standards (tech.md)

**Architecture Pattern**: Hybrid Desktop Application

- ✅ **Backend (Rust)**: Database schema changes and video detection logic
- ✅ **Frontend (React/TypeScript)**: Filter UI and video badge display
- ✅ **Tauri IPC**: Reuse existing `detect_course_videos` command
- ✅ **SQLite Database**: Extend existing `courses` table with `has_videos` column

**Technology Stack Compliance**:

- **Database**: sqlx + SQLite (existing)
- **Async Runtime**: tokio (existing)
- **State Management**: React Context API (existing filter state pattern)
- **Type Safety**: TypeScript strict mode with updated Course interface

### Project Structure (structure.md)

**Modified Files**:

```
apps/ocw-offline/src-tauri/src/
├── db.rs                     # Add has_videos column, migration, and queries
├── lib.rs                    # Optional: Add detect_all_videos command for batch detection

apps/ocw-offline/src/
├── types/Course.ts           # Add has_videos field
├── components/CourseBrowser.tsx  # Add filter checkbox and video badges
```

**No New Files Required** - This feature extends existing components only.

## Code Reuse Analysis

### Existing Components to Leverage

1. **`CourseBrowser.tsx`**:
   - ✅ Filter state management: `const [filter, setFilter] = useState(...)`
   - ✅ Filter checkbox pattern: Reuse "Show only downloaded" implementation
   - ✅ Course card rendering: Add video badge to existing card layout
   - ✅ Filtered courses logic: `filteredCourses.filter()` pattern

2. **`db.rs`**:
   - ✅ Migration pattern: Follow `migrate_db_v2()` and `migrate_db_v3()` structure
   - ✅ Query patterns: Extend `get_all_courses()` to include `has_videos`
   - ✅ Update patterns: Reference `upsert_courses()` for updating video status

3. **`lib.rs`**:
   - ✅ `detect_course_videos` command: Already exists, returns `Vec<VideoInfo>`
   - ✅ `AppState` pattern: Access db_pool for video detection
   - ✅ Error handling: `Result<T, String>` with `.map_err(|e| e.to_string())`

4. **`Course.ts` and `Course` struct**:
   - ✅ Existing structure: Simply add `has_videos: Option<bool>` (Rust) and `has_videos?: boolean | null` (TypeScript)

### Integration Points

**Database** (`db.rs`):
- Add `has_videos` column to `courses` table via migration
- Extend `Course` struct with `has_videos: Option<bool>`
- Update `get_all_courses()` to SELECT new column

**Frontend** (`CourseBrowser.tsx`):
- Extend filter state: `showOnlyVideos: boolean`
- Add filter logic: `course.has_videos === true`
- Display video badges on course cards

**Video Detection**:
- Reuse existing `detect_course_videos` Tauri command
- Call for each course in background (optional batch operation)
- Update database with result (true/false)

## Architecture

### High-Level Architecture Diagram

```mermaid
graph TD
    subgraph "Frontend (React/TypeScript)"
        UI[Course Browser UI]
        FILTER[Filter Controls]
        CARD[Course Cards]
        BADGE[Video Badges]
    end

    subgraph "Filter State"
        STATE["filter state: {
            level, department, search,
            showOnlyDownloaded,
            showOnlyVideos ← NEW
        }"]
    end

    subgraph "Tauri IPC Bridge"
        CMD1[load_cached_courses]
        CMD2[detect_course_videos ✓ exists]
        CMD3[update_course_has_videos ← NEW]
    end

    subgraph "Backend (Rust)"
        subgraph "db.rs"
            COURSE_TABLE[(courses table
                ...existing columns...
                has_videos BOOLEAN NULL ← NEW)]
            MIGRATE[migrate_db_v4]
            QUERY[get_all_courses]
            UPDATE[update_has_videos]
        end

        subgraph "lib.rs"
            DETECT[detect_course_videos
                ← REUSE EXISTING]
        end

        subgraph "video_scraper.rs ✓ exists"
            SCRAPE[extract_course_videos]
        end
    end

    UI --> FILTER
    FILTER --> STATE
    STATE --> UI

    UI -->|User refreshes| CMD1
    CMD1 --> QUERY
    QUERY --> COURSE_TABLE
    COURSE_TABLE -->|Course + has_videos| CARD

    CARD -->|has_videos=true| BADGE

    UI -->|Background detection| CMD2
    CMD2 --> DETECT
    DETECT --> SCRAPE
    SCRAPE -->|video count| CMD3
    CMD3 --> UPDATE
    UPDATE --> COURSE_TABLE

    FILTER -->|showOnlyVideos=true| CARD

    style STATE fill:#e1f5e1
    style COURSE_TABLE fill:#ffe6e6
    style DETECT fill:#e6f3ff
```

### Modular Design Principles

**Single File Responsibility**:
- `db.rs`: Only database schema and queries
- `CourseBrowser.tsx`: Only UI logic and filtering
- `lib.rs`: Only Tauri command wrappers

**Component Isolation**:
- Video detection is optional and non-blocking
- Filter works even with NULL `has_videos` values (unknown state)
- Existing filters remain unchanged

**Service Layer Separation**:
- Data Access: `db.rs` functions
- Business Logic: Video detection in `video_scraper.rs` (existing)
- Presentation: React filter UI and badges

## Components and Interfaces

### Component 1: Database Schema Extension (`db.rs`)

**Purpose**: Add `has_videos` column to courses table and provide query/update functions

**Database Migration**:

```rust
/// Migration v4: Add video availability tracking
pub async fn migrate_db_v4(pool: &SqlitePool) -> Result<()> {
    // Add has_videos column to courses table (NULL = unknown, TRUE = has videos, FALSE = no videos)
    sqlx::query("ALTER TABLE courses ADD COLUMN has_videos BOOLEAN NULL")
        .execute(pool)
        .await
        .ok(); // Ignore if column exists

    // Create index for filtering performance
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_courses_has_videos ON courses(has_videos)")
        .execute(pool)
        .await?;

    Ok(())
}
```

**Updated Course Struct**:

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
    pub downloaded: bool,
    pub download_path: Option<String>,
    pub created_at: String,
    pub has_videos: Option<bool>,  // ← NEW FIELD
}
```

**Public Interface**:

```rust
/// Update has_videos field for a course
pub async fn update_course_has_videos(
    pool: &SqlitePool,
    course_id: i64,
    has_videos: bool,
) -> Result<()>

/// Get count of courses with videos
pub async fn get_courses_with_videos_count(pool: &SqlitePool) -> Result<i64>
```

**Implementation**:

```rust
pub async fn update_course_has_videos(
    pool: &SqlitePool,
    course_id: i64,
    has_videos: bool,
) -> Result<()> {
    sqlx::query(
        r#"
        UPDATE courses
        SET has_videos = ?,
            updated_at = CURRENT_TIMESTAMP
        WHERE id = ?
        "#,
    )
    .bind(has_videos)
    .bind(course_id)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn get_courses_with_videos_count(pool: &SqlitePool) -> Result<i64> {
    let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM courses WHERE has_videos = true")
        .fetch_one(pool)
        .await?;

    Ok(count.0)
}
```

**Dependencies**:
- Existing sqlx and Course struct
- Follows migration pattern from `migrate_db_v2()` and `migrate_db_v3()`

**Reuses**:
- Migration pattern with `.ok()` for idempotency
- Index creation pattern from existing indexes
- Update pattern from `mark_course_downloaded()`

---

### Component 2: Tauri Command for Video Status Update (`lib.rs`)

**Purpose**: Expose video status update to frontend

**Public Interface**:

```rust
/// Update a course's video availability status
#[tauri::command]
async fn update_course_has_videos(
    state: State<'_, AppState>,
    course_id: i64,
    has_videos: bool,
) -> Result<String, String>
```

**Implementation**:

```rust
#[tauri::command]
async fn update_course_has_videos(
    state: State<'_, AppState>,
    course_id: i64,
    has_videos: bool,
) -> Result<String, String> {
    let pool_guard = state.db_pool.lock().await;
    let pool = pool_guard.as_ref().ok_or("Database not initialized")?;

    db::update_course_has_videos(pool, course_id, has_videos)
        .await
        .map_err(|e| e.to_string())?;

    Ok(format!("Updated course {} video status", course_id))
}
```

**Add to invoke_handler** (in `run()` function):

```rust
.invoke_handler(tauri::generate_handler![
    init_app,
    get_all_courses,
    download_course,
    get_storage_path,
    load_cached_courses,
    save_courses,
    get_sync_metadata,
    check_and_auto_sync,
    detect_course_videos,  // ← ALREADY EXISTS
    download_course_videos,
    get_course_videos,
    pause_download,
    resume_download,
    stop_download,
    get_download_states,
    update_course_has_videos,  // ← NEW
])
```

**Dependencies**:
- Reuses `AppState` pattern
- Reuses error handling pattern

**Reuses**:
- Command structure from existing commands like `save_courses`
- Database pool access pattern

---

### Component 3: TypeScript Course Interface Update

**Purpose**: Add `has_videos` field to TypeScript Course type

**File**: `apps/ocw-offline/src/types/Course.ts`

**Updated Interface**:

```typescript
export interface Course {
  id: number;
  course_id: string;
  title: string;
  department: string;
  level: string;
  url: string;
  description: string | null;
  downloaded: boolean;
  download_path: string | null;
  created_at: string;
  has_videos?: boolean | null;  // ← NEW FIELD (optional for backward compatibility)
}
```

**Dependencies**: None (pure interface)

**Reuses**: Existing Course interface structure

---

### Component 4: Course Browser Filter UI (`CourseBrowser.tsx`)

**Purpose**: Add video filter checkbox and video badges to course cards

**Updated Filter State**:

```typescript
const [filter, setFilter] = useState({
  level: '',
  department: '',
  search: '',
  showOnlyDownloaded: false,
  showOnlyVideos: false,  // ← NEW
});
```

**Updated Filter Logic**:

```typescript
const filteredCourses = courses.filter(course => {
  const matchesLevel = !filter.level || course.level === filter.level;
  const matchesDept = !filter.department || course.department.includes(filter.department);
  const matchesSearch = !filter.search ||
    course.title.toLowerCase().includes(filter.search.toLowerCase()) ||
    course.course_id.toLowerCase().includes(filter.search.toLowerCase());
  const matchesDownloaded = !filter.showOnlyDownloaded || course.downloaded;
  const matchesVideos = !filter.showOnlyVideos || course.has_videos === true;  // ← NEW

  return matchesLevel && matchesDept && matchesSearch && matchesDownloaded && matchesVideos;
});
```

**Filter UI** (add after "Show only downloaded" checkbox):

```typescript
<label className="action-buttons-row">
  <input
    className="action-buttons-row"
    type="checkbox"
    checked={filter.showOnlyVideos}
    onChange={(e) => setFilter({ ...filter, showOnlyVideos: e.target.checked })}
  />
  <span className="action-buttons-row">Show only courses with videos</span>
</label>
```

**Video Badge on Course Card** (add in course card rendering):

```typescript
{course.has_videos === true && (
  <p className="course-card-info-row">
    <strong className="course-card-label">📹 Has Videos</strong>
  </p>
)}

{course.has_videos === false && (
  <p className="course-card-info-row" style={{opacity: 0.6}}>
    <span className="course-card-label">No videos</span>
  </p>
)}

{course.has_videos === null && (
  <p className="course-card-info-row" style={{opacity: 0.4}}>
    <span className="course-card-label">Video status unknown</span>
  </p>
)}
```

**Dependencies**:
- Existing filter state pattern
- Existing checkbox pattern
- `invoke` from '@tauri-apps/api/core' (already imported)

**Reuses**:
- Filter state management from existing filters
- Checkbox UI pattern from "Show only downloaded"
- Course card structure from existing rendering

---

### Component 5: Background Video Detection (Optional Enhancement)

**Purpose**: Automatically detect videos for all courses in background after sync

**Implementation in `CourseBrowser.tsx`**:

```typescript
const detectVideosForAllCourses = async () => {
  const coursesToCheck = courses.filter(c => c.has_videos === null || c.has_videos === undefined);

  let completed = 0;
  for (const course of coursesToCheck) {
    try {
      const videos = await invoke<VideoInfo[]>('detect_course_videos', {
        courseUrl: course.url,
        courseId: course.id,
      });

      const hasVideos = videos.length > 0;

      // Update database
      await invoke('update_course_has_videos', {
        courseId: course.id,
        hasVideos: hasVideos,
      });

      completed++;

      // Rate limiting: 500ms delay between requests
      await new Promise(resolve => setTimeout(resolve, 500));
    } catch (err) {
      console.error(`Failed to detect videos for ${course.course_id}:`, err);
    }
  }

  // Reload courses to show updated video badges
  await loadCachedCourses();

  alert(`Video detection complete: ${completed}/${coursesToCheck.length} courses processed`);
};
```

**Trigger Button** (add near refresh button):

```typescript
<button onClick={detectVideosForAllCourses} disabled={loading}>
  🔍 Detect Videos for All Courses
</button>
```

**Dependencies**:
- `detect_course_videos` command (existing)
- `update_course_has_videos` command (new)
- `loadCachedCourses` function (existing)

**Reuses**:
- Loop pattern for processing multiple courses
- Rate limiting with setTimeout
- Error handling with try/catch

---

## Data Models

### Updated Course Model (Rust)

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
    pub downloaded: bool,
    pub download_path: Option<String>,
    pub created_at: String,
    pub has_videos: Option<bool>,  // NULL = unknown, TRUE = has videos, FALSE = no videos
}
```

### Updated Course Interface (TypeScript)

```typescript
export interface Course {
  id: number;
  course_id: string;
  title: string;
  department: string;
  level: string;
  url: string;
  description: string | null;
  downloaded: boolean;
  download_path: string | null;
  created_at: string;
  has_videos?: boolean | null;  // undefined/null = unknown, true = has videos, false = no videos
}
```

### Database Schema Change

```sql
-- Migration v4
ALTER TABLE courses ADD COLUMN has_videos BOOLEAN NULL;
CREATE INDEX IF NOT EXISTS idx_courses_has_videos ON courses(has_videos);
```

**Column Semantics**:
- `NULL`: Video status unknown (not yet detected)
- `TRUE`: Course has at least one video
- `FALSE`: Course has no videos (confirmed)

## Error Handling

### Error Scenarios

1. **Video Detection Fails for a Course**
   - **Handling**: Log error, continue with other courses, keep `has_videos` as NULL
   - **User Impact**: Course shows "Video status unknown", filter doesn't exclude it

2. **Database Migration Fails**
   - **Handling**: Migration wrapped in `.ok()` - gracefully skip if column exists
   - **User Impact**: None - column addition is idempotent

3. **Update Command Fails**
   - **Handling**: Return error to frontend, log to console
   - **User Impact**: Video status not saved, but user can retry detection

4. **Network Error During Batch Detection**
   - **Handling**: Catch error for individual course, continue batch process
   - **User Impact**: Some courses may have unknown status, user can re-run detection

5. **User Filters by Videos When All Status is Unknown**
   - **Handling**: No courses shown (expected behavior)
   - **User Impact**: Message: "No courses with videos found. Try detecting videos first."

## Testing Strategy

### Unit Testing

**Backend Tests** (in `db.rs`):

```rust
#[tokio::test]
async fn test_update_course_has_videos() {
    let pool = setup_test_db().await;

    // Insert course
    let courses = vec![CourseInfo { ... }];
    upsert_courses(&pool, &courses).await.unwrap();
    let course_id = get_all_courses(&pool).await.unwrap()[0].id;

    // Update has_videos
    update_course_has_videos(&pool, course_id, true).await.unwrap();

    // Verify update
    let updated = get_all_courses(&pool).await.unwrap();
    assert_eq!(updated[0].has_videos, Some(true));
}

#[tokio::test]
async fn test_filter_courses_with_videos() {
    let pool = setup_test_db().await;

    // Insert courses with different video statuses
    // ... insert 3 courses ...
    // Set has_videos: Some(true), Some(false), None

    // Query courses WHERE has_videos = true
    let with_videos = sqlx::query_as::<_, Course>(
        "SELECT * FROM courses WHERE has_videos = true"
    )
    .fetch_all(&pool)
    .await
    .unwrap();

    assert_eq!(with_videos.len(), 1);
}
```

### Integration Testing

**Frontend Integration**:

1. **Filter Toggle**: Verify checking "Show only courses with videos" filters list correctly
2. **Badge Display**: Verify video badges appear for courses with `has_videos: true`
3. **Unknown State**: Verify courses with `has_videos: null` show "unknown" badge
4. **Combined Filters**: Verify video filter works with level + department + search filters

**End-to-End Flow**:

1. Sync courses → All have `has_videos: null`
2. Run "Detect Videos" → Some courses updated to true/false
3. Check video filter → Only video courses shown
4. Uncheck filter → All courses shown again

### End-to-End Testing

**User Scenarios**:

1. **First-Time User**:
   - Sync courses
   - All courses show "Video status unknown"
   - Click "Detect Videos for All Courses"
   - Wait for progress
   - See video badges appear
   - Filter by videos → See only video courses

2. **Incremental Detection**:
   - View course without video status
   - Click individual "Check for videos" button (if implemented)
   - Badge updates immediately

3. **Persistence**:
   - Detect videos
   - Close app
   - Reopen app
   - Video badges still visible (cached in database)

## Performance Considerations

### Optimizations

1. **Index on `has_videos`**:
   - `CREATE INDEX idx_courses_has_videos ON courses(has_videos)`
   - Speeds up filtering queries

2. **Batch Detection with Rate Limiting**:
   - 500ms delay between detection requests
   - Prevents overwhelming MIT OCW servers
   - Processes ~120 courses per minute

3. **Client-Side Filtering**:
   - Filter logic runs in-memory on frontend
   - No database query needed for filter toggle
   - Instant UI response

4. **Lazy Detection**:
   - Only detect videos when user clicks "Detect Videos"
   - Don't auto-detect on every sync (optional enhancement)

### Database Performance

- **Column Addition**: Minimal overhead (1 bit per row)
- **Index**: Small size, boolean index is fast
- **Query Impact**: `WHERE has_videos = true` is indexed, O(log n) lookup

## Migration Strategy

### Database Migration

**Step 1**: Add migration function to `db.rs`

```rust
pub async fn migrate_db_v4(pool: &SqlitePool) -> Result<()> {
    sqlx::query("ALTER TABLE courses ADD COLUMN has_videos BOOLEAN NULL")
        .execute(pool)
        .await
        .ok();

    sqlx::query("CREATE INDEX IF NOT EXISTS idx_courses_has_videos ON courses(has_videos)")
        .execute(pool)
        .await?;

    Ok(())
}
```

**Step 2**: Call migration in `init_db()`

```rust
pub async fn init_db(db_path: &str) -> Result<SqlitePool> {
    // ... existing table creation ...

    // Run migrations
    migrate_db_v2(&pool).await?;
    migrate_db_v3(&pool).await?;
    migrate_db_v4(&pool).await?;  // ← ADD THIS

    Ok(pool)
}
```

### Backward Compatibility

- **Existing Courses**: All have `has_videos = NULL` after migration
- **Existing Code**: TypeScript interface uses `has_videos?: boolean | null` (optional field)
- **Filtering**: NULL values are excluded from "show only videos" filter (expected behavior)

## Alternative Approaches Considered

### Alternative 1: Store Video Count Instead of Boolean

**Pros**: More informative (show "24 videos" instead of just "Has Videos")

**Cons**:
- Requires INTEGER column instead of BOOLEAN
- Must update count on every video detection
- More complex filtering logic

**Decision**: Deferred to future enhancement (REQ-4 in requirements)

### Alternative 2: Store Video IDs in courses Table

**Pros**: No need for separate `course_content` table queries

**Cons**:
- Denormalization (duplicates data)
- Complex JSON/array storage in SQLite
- Violates database normalization

**Decision**: Rejected - use existing `course_content` table for video details

### Alternative 3: Frontend-Only State (No Database Storage)

**Pros**: No migration needed, simpler implementation

**Cons**:
- Loses video status on app restart
- Must re-detect videos every session
- Poor user experience

**Decision**: Rejected - database caching is essential for UX

## Future Enhancements

1. **Video Count Display**: Show exact number of videos per course (already exists in `course_content` table)
2. **Video Quality Indicators**: Badge showing HD availability
3. **Sorting by Videos**: Sort courses by video count (descending)
4. **Smart Auto-Detection**: Detect videos on first view of each course (lazy loading)
5. **Video Preview**: Show first video thumbnail on course card
6. **Batch Export**: Export list of courses with videos (CSV/JSON)
