# Design: Course Data Caching

## Overview

This design implements persistent course catalog caching with automatic weekly refresh and manual update capabilities. The solution extends the existing database schema, adds new Tauri commands, and enhances the frontend to display cached data on startup.

## Architecture

### System Components

```
┌──────────────────────────────────────────────────────────────┐
│                       Frontend (React)                        │
│  ┌──────────────────┐  ┌────────────────┐  ┌──────────────┐ │
│  │  CourseBrowser   │  │ CacheIndicator │  │RefreshButton │ │
│  │   Component      │  │   Component    │  │              │ │
│  └────────┬─────────┘  └───────┬────────┘  └──────┬───────┘ │
│           │                    │                    │         │
│  ┌────────▼────────────────────▼────────────────────▼──────┐ │
│  │               ocw-sdk (NPM Package)                      │ │
│  │            fetchCourses() - Fetches from MIT API         │ │
│  └──────────────────────────┬───────────────────────────────┘ │
│                             │                                 │
└─────────────────────────────┼─────────────────────────────────┘
                              │
                 Tauri IPC Bridge (JSON)
                              │
                              ▼
┌─────────────────────────────────────────────────────────────┐
│                      Backend (Rust)                          │
│  ┌──────────────────────────────────────────────────────┐   │
│  │              Tauri Commands (lib.rs)                 │   │
│  │  - load_cached_courses()        (reads from DB)      │   │
│  │  - save_courses(courses)        (writes to DB)       │   │
│  │  - get_sync_metadata()          (reads metadata)     │   │
│  │  - check_and_auto_sync()        (checks staleness)   │   │
│  └─────────────────────┬────────────────────────────────┘   │
│                        │                                     │
│  ┌─────────────────────▼────────────────────────────────┐   │
│  │         Database Module (db.rs)                      │   │
│  │  - upsert_courses()          (INSERT ON CONFLICT)    │   │
│  │  - get_all_courses()         (SELECT all courses)    │   │
│  │  - update_sync_metadata()    (UPDATE metadata)       │   │
│  │  - get_sync_metadata()       (SELECT metadata)       │   │
│  └─────────────────────┬────────────────────────────────┘   │
│                        │                                     │
└────────────────────────┼─────────────────────────────────────┘
                         │
                         ▼
              ┌──────────────────────┐
              │  SQLite Database     │
              │  - courses table     │
              │  - sync_metadata     │
              └──────────────────────┘
```

**Key Architecture Decision**: Frontend uses `ocw-sdk` NPM package to fetch courses from MIT OCW API. Backend is purely for database storage and retrieval - no API fetching logic in Rust.

## Database Design

### Schema Updates

#### Extended `courses` Table

```sql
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
    created_at TEXT DEFAULT CURRENT_TIMESTAMP,
    updated_at TEXT DEFAULT CURRENT_TIMESTAMP,  -- NEW
    last_synced_at TEXT DEFAULT CURRENT_TIMESTAMP  -- NEW
);
```

**New Fields**:
- `updated_at`: Timestamp of last modification
- `last_synced_at`: When this course was last fetched from API

#### New `sync_metadata` Table

```sql
CREATE TABLE IF NOT EXISTS sync_metadata (
    id INTEGER PRIMARY KEY CHECK (id = 1),  -- Single row table
    last_sync_timestamp TEXT NOT NULL,
    sync_status TEXT NOT NULL CHECK (sync_status IN ('success', 'failed', 'in_progress')),
    total_courses INTEGER NOT NULL DEFAULT 0,
    error_message TEXT,
    created_at TEXT DEFAULT CURRENT_TIMESTAMP,
    updated_at TEXT DEFAULT CURRENT_TIMESTAMP
);
```

**Purpose**: Track global sync state
**Constraint**: Single row enforced by `CHECK (id = 1)`

### Database Operations

#### Course Upsert Operation

```rust
pub async fn upsert_courses(
    pool: &SqlitePool,
    courses: &[CourseInfo]
) -> Result<usize> {
    let mut tx = pool.begin().await?;
    let mut count = 0;

    for course in courses {
        sqlx::query(
            r#"
            INSERT INTO courses (
                course_id, title, department, level, url, description,
                last_synced_at, updated_at
            )
            VALUES (?, ?, ?, ?, ?, ?, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)
            ON CONFLICT(course_id) DO UPDATE SET
                title = excluded.title,
                department = excluded.department,
                level = excluded.level,
                url = excluded.url,
                description = excluded.description,
                last_synced_at = CURRENT_TIMESTAMP,
                updated_at = CURRENT_TIMESTAMP
            "#,
        )
        .bind(&course.course_id)
        .bind(&course.title)
        .bind(&course.department)
        .bind(&course.level)
        .bind(&course.url)
        .bind(&course.description)
        .execute(&mut *tx)
        .await?;

        count += 1;
    }

    tx.commit().await?;
    Ok(count)
}
```

**Features**:
- Atomic transaction for all courses
- Upsert logic: insert new, update existing
- Automatic timestamp updates
- Returns count of affected rows

#### Sync Metadata Operations

```rust
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct SyncMetadata {
    pub id: i64,
    pub last_sync_timestamp: String,
    pub sync_status: String,
    pub total_courses: i64,
    pub error_message: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

pub async fn get_sync_metadata(pool: &SqlitePool) -> Result<Option<SyncMetadata>> {
    let metadata = sqlx::query_as::<_, SyncMetadata>(
        "SELECT * FROM sync_metadata WHERE id = 1"
    )
    .fetch_optional(pool)
    .await?;

    Ok(metadata)
}

pub async fn update_sync_metadata(
    pool: &SqlitePool,
    status: &str,
    total_courses: i64,
    error_message: Option<&str>,
) -> Result<()> {
    sqlx::query(
        r#"
        INSERT INTO sync_metadata (
            id, last_sync_timestamp, sync_status, total_courses, error_message
        )
        VALUES (1, CURRENT_TIMESTAMP, ?, ?, ?)
        ON CONFLICT(id) DO UPDATE SET
            last_sync_timestamp = CURRENT_TIMESTAMP,
            sync_status = excluded.sync_status,
            total_courses = excluded.total_courses,
            error_message = excluded.error_message,
            updated_at = CURRENT_TIMESTAMP
        "#,
    )
    .bind(status)
    .bind(total_courses)
    .bind(error_message)
    .execute(pool)
    .await?;

    Ok(())
}
```

## Backend Implementation

### Tauri Commands

#### 1. Load Cached Courses

```rust
#[tauri::command]
async fn load_cached_courses(
    state: State<'_, AppState>
) -> Result<Vec<db::Course>, String> {
    let pool_guard = state.db_pool.lock().await;
    let pool = pool_guard
        .as_ref()
        .ok_or("Database not initialized")?;

    let courses = db::get_all_courses(pool)
        .await
        .map_err(|e| e.to_string())?;

    Ok(courses)
}
```

**Purpose**: Retrieve all cached courses from database
**Called**: On app startup, after filters change
**Returns**: Vector of Course structs

#### 2. Save Courses After Fetch

```rust
#[tauri::command]
async fn save_courses(
    state: State<'_, AppState>,
    courses: Vec<scraper::CourseInfo>,
) -> Result<String, String> {
    let pool_guard = state.db_pool.lock().await;
    let pool = pool_guard
        .as_ref()
        .ok_or("Database not initialized")?;

    // Start sync
    db::update_sync_metadata(pool, "in_progress", 0, None)
        .await
        .map_err(|e| e.to_string())?;

    // Upsert courses
    let count = db::upsert_courses(pool, &courses)
        .await
        .map_err(|e| {
            // Mark as failed
            let _ = futures::executor::block_on(
                db::update_sync_metadata(pool, "failed", 0, Some(&e.to_string()))
            );
            e.to_string()
        })?;

    // Mark as success
    db::update_sync_metadata(pool, "success", count as i64, None)
        .await
        .map_err(|e| e.to_string())?;

    Ok(format!("Saved {} courses to database", count))
}
```

**Purpose**: Persist fetched courses to database
**Called**: After successful API fetch
**Updates**: Courses table and sync metadata

#### 3. Get Sync Metadata

```rust
#[tauri::command]
async fn get_sync_metadata(
    state: State<'_, AppState>
) -> Result<Option<db::SyncMetadata>, String> {
    let pool_guard = state.db_pool.lock().await;
    let pool = pool_guard
        .as_ref()
        .ok_or("Database not initialized")?;

    let metadata = db::get_sync_metadata(pool)
        .await
        .map_err(|e| e.to_string())?;

    Ok(metadata)
}
```

**Purpose**: Get sync status and timestamp
**Returns**: Sync metadata or None if never synced

#### 4. Check and Auto-Sync

```rust
#[tauri::command]
async fn check_and_auto_sync(
    state: State<'_, AppState>,
    app_handle: tauri::AppHandle,
) -> Result<String, String> {
    let pool_guard = state.db_pool.lock().await;
    let pool = pool_guard
        .as_ref()
        .ok_or("Database not initialized")?;

    let metadata = db::get_sync_metadata(pool)
        .await
        .map_err(|e| e.to_string())?;

    let should_sync = match metadata {
        None => true,  // Never synced
        Some(meta) => {
            // Check if last sync > 7 days ago
            let last_sync = chrono::DateTime::parse_from_rfc3339(&meta.last_sync_timestamp)
                .map_err(|e| e.to_string())?;
            let now = chrono::Utc::now();
            let duration = now.signed_duration_since(last_sync);

            duration.num_days() >= 7
        }
    };

    if should_sync {
        // Spawn background sync task
        let pool_clone = pool.clone();
        tokio::spawn(async move {
            if let Err(e) = perform_background_sync(&pool_clone).await {
                eprintln!("Background sync failed: {}", e);
            }
        });

        Ok("Background sync started".to_string())
    } else {
        Ok("Cache is fresh, no sync needed".to_string())
    }
}

async fn perform_background_sync(pool: &SqlitePool) -> Result<()> {
    // Update status to in_progress
    db::update_sync_metadata(pool, "in_progress", 0, None).await?;

    // Fetch courses
    match scraper::fetch_course_catalog().await {
        Ok(courses) => {
            let count = db::upsert_courses(pool, &courses).await?;
            db::update_sync_metadata(pool, "success", count as i64, None).await?;
            Ok(())
        }
        Err(e) => {
            db::update_sync_metadata(pool, "failed", 0, Some(&e.to_string())).await?;
            Err(e)
        }
    }
}
```

**Purpose**: Check staleness and trigger background sync
**Called**: On app startup
**Runs**: Async background task if sync needed

#### 5. Manual Sync

```rust
#[tauri::command]
async fn manual_sync_courses(
    state: State<'_, AppState>
) -> Result<String, String> {
    let pool_guard = state.db_pool.lock().await;
    let pool = pool_guard
        .as_ref()
        .ok_or("Database not initialized")?;

    // Mark as in progress
    db::update_sync_metadata(pool, "in_progress", 0, None)
        .await
        .map_err(|e| e.to_string())?;

    // Fetch courses
    let courses = scraper::fetch_course_catalog()
        .await
        .map_err(|e| {
            let _ = futures::executor::block_on(
                db::update_sync_metadata(pool, "failed", 0, Some(&e.to_string()))
            );
            e.to_string()
        })?;

    // Save courses
    let count = db::upsert_courses(pool, &courses)
        .await
        .map_err(|e| e.to_string())?;

    // Update metadata
    db::update_sync_metadata(pool, "success", count as i64, None)
        .await
        .map_err(|e| e.to_string())?;

    Ok(format!("Successfully synced {} courses", count))
}
```

**Purpose**: Force immediate sync regardless of staleness
**Called**: When user clicks "Refresh" button
**Blocks**: Until sync completes

### Updated `lib.rs` Integration

```rust
pub fn run() {
    // ... existing code ...

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_http::init())
        .manage(AppState {
            db_pool: Mutex::new(None),
            storage_path: Mutex::new(storage_path),
        })
        .invoke_handler(tauri::generate_handler![
            init_app,
            fetch_courses,  // Existing
            get_all_courses,  // Existing
            download_course,  // Existing
            get_storage_path,  // Existing
            load_cached_courses,  // NEW
            save_courses,  // NEW
            get_sync_metadata,  // NEW
            check_and_auto_sync,  // NEW
            manual_sync_courses,  // NEW
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

## Frontend Implementation

### Updated Types (`types.ts`)

```typescript
export interface SyncMetadata {
  id: number;
  last_sync_timestamp: string;
  sync_status: 'success' | 'failed' | 'in_progress';
  total_courses: number;
  error_message: string | null;
  created_at: string;
  updated_at: string;
}

export interface CacheStatus {
  isStale: boolean;
  lastSyncDate: Date | null;
  daysSinceSync: number;
  freshnessLevel: 'fresh' | 'stale' | 'very-stale';
}
```

### Cache Status Hook (`src/hooks/useCacheStatus.ts`)

```typescript
import { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { SyncMetadata, CacheStatus } from '../types';

export function useCacheStatus() {
  const [status, setStatus] = useState<CacheStatus>({
    isStale: false,
    lastSyncDate: null,
    daysSinceSync: 0,
    freshnessLevel: 'fresh',
  });
  const [metadata, setMetadata] = useState<SyncMetadata | null>(null);

  const fetchMetadata = async () => {
    try {
      const meta = await invoke<SyncMetadata | null>('get_sync_metadata');
      setMetadata(meta);

      if (meta) {
        const lastSync = new Date(meta.last_sync_timestamp);
        const now = new Date();
        const daysDiff = Math.floor(
          (now.getTime() - lastSync.getTime()) / (1000 * 60 * 60 * 24)
        );

        let freshnessLevel: 'fresh' | 'stale' | 'very-stale' = 'fresh';
        if (daysDiff >= 14) {
          freshnessLevel = 'very-stale';
        } else if (daysDiff >= 7) {
          freshnessLevel = 'stale';
        }

        setStatus({
          isStale: daysDiff >= 7,
          lastSyncDate: lastSync,
          daysSinceSync: daysDiff,
          freshnessLevel,
        });
      }
    } catch (err) {
      console.error('Failed to fetch cache metadata:', err);
    }
  };

  useEffect(() => {
    fetchMetadata();
  }, []);

  return { status, metadata, refetch: fetchMetadata };
}
```

### Cache Indicator Component (`src/components/CacheIndicator.tsx`)

```typescript
import { useCacheStatus } from '../hooks/useCacheStatus';

export function CacheIndicator() {
  const { status, metadata } = useCacheStatus();

  if (!metadata) {
    return (
      <div style={{ padding: '10px', backgroundColor: 'var(--bg-secondary)' }}>
        No cached data. Click "Fetch Courses" to load courses.
      </div>
    );
  }

  const freshnessColors = {
    fresh: '#4ade80',
    stale: '#fbbf24',
    'very-stale': '#ef4444',
  };

  const formatDate = (date: Date) => {
    const rtf = new Intl.RelativeTimeFormat('en', { numeric: 'auto' });
    const daysDiff = status.daysSinceSync;

    if (daysDiff === 0) return 'today';
    if (daysDiff === 1) return 'yesterday';
    return rtf.format(-daysDiff, 'day');
  };

  return (
    <div
      style={{
        padding: '10px',
        backgroundColor: 'var(--bg-secondary)',
        borderLeft: `4px solid ${freshnessColors[status.freshnessLevel]}`,
        display: 'flex',
        justifyContent: 'space-between',
        alignItems: 'center',
      }}
    >
      <div>
        <strong>Cache Status:</strong>{' '}
        {metadata.total_courses} courses •{' '}
        Last updated {status.lastSyncDate && formatDate(status.lastSyncDate)}
      </div>
      {metadata.sync_status === 'in_progress' && <span>⏳ Syncing...</span>}
      {metadata.sync_status === 'failed' && (
        <span style={{ color: '#ef4444' }}>❌ Last sync failed</span>
      )}
    </div>
  );
}
```

### Updated CourseBrowser Component

```typescript
import { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { CourseInfo } from '../types';
import { CacheIndicator } from './CacheIndicator';
import { useCacheStatus } from '../hooks/useCacheStatus';

export function CourseBrowser() {
  const [courses, setCourses] = useState<CourseInfo[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [filter, setFilter] = useState({ level: '', department: '', search: '' });
  const { refetch: refetchMetadata } = useCacheStatus();

  // Load cached courses on mount
  useEffect(() => {
    loadCachedCourses();
    checkAutoSync();
  }, []);

  const loadCachedCourses = async () => {
    try {
      const cachedCourses = await invoke<CourseInfo[]>('load_cached_courses');
      setCourses(cachedCourses);
    } catch (err) {
      console.error('Failed to load cached courses:', err);
      // Not a critical error - user can still fetch fresh
    }
  };

  const checkAutoSync = async () => {
    try {
      await invoke('check_and_auto_sync');
      // Refresh metadata after check
      setTimeout(() => {
        refetchMetadata();
        loadCachedCourses();
      }, 1000);
    } catch (err) {
      console.error('Auto-sync check failed:', err);
    }
  };

  const handleManualRefresh = async () => {
    setLoading(true);
    setError(null);

    try {
      const result = await invoke<string>('manual_sync_courses');
      alert(result);
      await loadCachedCourses();
      refetchMetadata();
    } catch (err) {
      setError(String(err));
    } finally {
      setLoading(false);
    }
  };

  const filteredCourses = courses.filter(course => {
    const matchesLevel = !filter.level || course.level === filter.level;
    const matchesDept = !filter.department || course.department.includes(filter.department);
    const matchesSearch = !filter.search ||
      course.title.toLowerCase().includes(filter.search.toLowerCase()) ||
      course.course_id.toLowerCase().includes(filter.search.toLowerCase());
    return matchesLevel && matchesDept && matchesSearch;
  });

  return (
    <div style={{ padding: '20px' }}>
      <h2>MIT OpenCourseWare - Course Browser</h2>

      <CacheIndicator />

      <div style={{ marginBottom: '20px', marginTop: '20px' }}>
        <button onClick={handleManualRefresh} disabled={loading}>
          {loading ? 'Refreshing...' : '🔄 Refresh Courses'}
        </button>
      </div>

      {error && (
        <div style={{ color: 'red', marginBottom: '20px' }}>
          Error: {error}
        </div>
      )}

      {/* Filter UI - unchanged */}
      <div style={{ marginBottom: '20px', display: 'flex', gap: '10px' }}>
        {/* ... existing filter inputs ... */}
      </div>

      {/* Course Grid - unchanged */}
      <div style={{ display: 'grid', gap: '15px' }}>
        {filteredCourses.length === 0 && !loading && (
          <p>No courses found. Click "Refresh Courses" to load from MIT OCW.</p>
        )}

        {filteredCourses.map((course) => (
          <div key={course.course_id} /* ... existing course card ... */>
            {/* ... */}
          </div>
        ))}
      </div>
    </div>
  );
}
```

## Data Flow

### Startup Flow

```
1. User opens app
   ↓
2. App.tsx renders CourseBrowser
   ↓
3. useEffect triggers:
   ├─→ loadCachedCourses()
   │   └─→ invoke('load_cached_courses') → Display immediately
   └─→ checkAutoSync()
       ├─→ invoke('check_and_auto_sync')
       │   ├─→ Check sync_metadata.last_sync_timestamp
       │   └─→ If > 7 days: spawn background_sync()
       └─→ After 1s: Refresh metadata + reload courses
```

### Manual Refresh Flow

```
1. User clicks "Refresh Courses"
   ↓
2. handleManualRefresh()
   ├─→ setLoading(true)
   ├─→ invoke('manual_sync_courses')
   │   ├─→ update_sync_metadata(status='in_progress')
   │   ├─→ fetch_course_catalog() from MIT
   │   ├─→ upsert_courses() to database
   │   └─→ update_sync_metadata(status='success')
   ├─→ loadCachedCourses()
   ├─→ refetchMetadata()
   └─→ setLoading(false)
```

## Error Handling

### Database Errors

```rust
// Rollback transaction on error
match upsert_courses(&pool, &courses).await {
    Ok(count) => Ok(count),
    Err(e) => {
        eprintln!("Upsert failed: {}", e);
        // Transaction auto-rolls back on drop
        Err(e)
    }
}
```

### Network Errors

```rust
// Retry logic with exponential backoff
async fn fetch_with_retry(max_retries: u32) -> Result<Vec<CourseInfo>> {
    let mut retries = 0;
    loop {
        match scraper::fetch_course_catalog().await {
            Ok(courses) => return Ok(courses),
            Err(e) if retries < max_retries => {
                retries += 1;
                let delay = Duration::from_secs(2_u64.pow(retries));
                tokio::time::sleep(delay).await;
            }
            Err(e) => return Err(e),
        }
    }
}
```

### UI Error States

```typescript
// Graceful degradation
try {
  const courses = await invoke('load_cached_courses');
  setCourses(courses);
} catch (err) {
  // Don't block UI - show empty state
  console.error('Cache load failed:', err);
  setCourses([]);
}
```

## Performance Optimizations

### 1. Batch Inserts

```rust
// Use transaction for batch upserts
let mut tx = pool.begin().await?;
for course in courses {
    // Insert in transaction
}
tx.commit().await?;  // Single commit
```

### 2. Index Creation

```sql
CREATE INDEX IF NOT EXISTS idx_courses_course_id ON courses(course_id);
CREATE INDEX IF NOT EXISTS idx_courses_last_synced ON courses(last_synced_at);
CREATE INDEX IF NOT EXISTS idx_courses_department ON courses(department);
CREATE INDEX IF NOT EXISTS idx_courses_level ON courses(level);
```

### 3. Lazy Loading

```typescript
// Only load first 100 courses initially
const [displayLimit, setDisplayLimit] = useState(100);

// Infinite scroll to load more
useEffect(() => {
  const handleScroll = () => {
    if (isNearBottom()) {
      setDisplayLimit(prev => prev + 100);
    }
  };
  window.addEventListener('scroll', handleScroll);
  return () => window.removeEventListener('scroll', handleScroll);
}, []);
```

## Testing Strategy

### Unit Tests

**Backend (Rust)**:
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_upsert_courses() {
        let pool = setup_test_db().await;
        let courses = vec![/* test data */];

        let count = upsert_courses(&pool, &courses).await.unwrap();
        assert_eq!(count, courses.len());

        // Verify no duplicates
        let count2 = upsert_courses(&pool, &courses).await.unwrap();
        assert_eq!(count2, courses.len());
    }

    #[tokio::test]
    async fn test_sync_metadata_update() {
        let pool = setup_test_db().await;

        update_sync_metadata(&pool, "success", 100, None).await.unwrap();
        let meta = get_sync_metadata(&pool).await.unwrap().unwrap();

        assert_eq!(meta.sync_status, "success");
        assert_eq!(meta.total_courses, 100);
    }
}
```

**Frontend (TypeScript)**:
```typescript
describe('useCacheStatus', () => {
  it('calculates freshness correctly', () => {
    const lastSync = new Date();
    lastSync.setDate(lastSync.getDate() - 3);

    const status = calculateFreshness(lastSync);
    expect(status.freshnessLevel).toBe('fresh');
  });

  it('detects stale data', () => {
    const lastSync = new Date();
    lastSync.setDate(lastSync.getDate() - 10);

    const status = calculateFreshness(lastSync);
    expect(status.isStale).toBe(true);
    expect(status.freshnessLevel).toBe('stale');
  });
});
```

### Integration Tests

```rust
#[tokio::test]
async fn test_full_sync_flow() {
    let pool = setup_test_db().await;

    // Initial sync
    let courses = fetch_course_catalog().await.unwrap();
    let count = upsert_courses(&pool, &courses).await.unwrap();
    update_sync_metadata(&pool, "success", count as i64, None).await.unwrap();

    // Verify courses in DB
    let db_courses = get_all_courses(&pool).await.unwrap();
    assert_eq!(db_courses.len(), count);

    // Verify metadata
    let meta = get_sync_metadata(&pool).await.unwrap().unwrap();
    assert_eq!(meta.sync_status, "success");
}
```

## Migration Strategy

### Schema Migration

```rust
pub async fn migrate_db_v2(pool: &SqlitePool) -> Result<()> {
    // Add new columns if they don't exist
    sqlx::query(
        "ALTER TABLE courses ADD COLUMN updated_at TEXT DEFAULT CURRENT_TIMESTAMP"
    )
    .execute(pool)
    .await
    .ok();  // Ignore if column exists

    sqlx::query(
        "ALTER TABLE courses ADD COLUMN last_synced_at TEXT DEFAULT CURRENT_TIMESTAMP"
    )
    .execute(pool)
    .await
    .ok();

    // Create sync_metadata table
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS sync_metadata (
            id INTEGER PRIMARY KEY CHECK (id = 1),
            last_sync_timestamp TEXT NOT NULL,
            sync_status TEXT NOT NULL,
            total_courses INTEGER NOT NULL DEFAULT 0,
            error_message TEXT,
            created_at TEXT DEFAULT CURRENT_TIMESTAMP,
            updated_at TEXT DEFAULT CURRENT_TIMESTAMP
        )
        "#,
    )
    .execute(pool)
    .await?;

    Ok(())
}
```

## Security Considerations

1. **SQL Injection**: Use parameterized queries (already implemented via sqlx)
2. **Transaction Safety**: Use transactions for multi-row operations
3. **Error Leakage**: Don't expose internal errors to UI (map to user-friendly messages)
4. **API Rate Limiting**: Respect MIT's API rate limits (currently not implemented - future enhancement)

## Future Enhancements

1. **Differential Sync**: Only fetch courses modified since last sync
2. **Compression**: Use SQLite compression for description field
3. **Full-Text Search**: SQLite FTS5 for fast searching
4. **Sync Scheduling**: User-configurable sync intervals
5. **Background Service**: Platform-specific background sync when app closed
6. **Conflict Resolution**: Handle concurrent writes (if multi-user support added)
