# Tasks: Course Data Caching

## Overview

Implementation tasks for the course data caching feature. Tasks are ordered for logical implementation flow and dependencies.

---

## Task 1: Extend Database Schema

**Status**: `[x]`

**Files**:
- `apps/ocw-offline/src-tauri/src/db.rs`

**Description**:
Add new database tables and fields to support course caching and sync metadata tracking.

**Changes**:
1. Add `updated_at` and `last_synced_at` columns to `courses` table
2. Create new `sync_metadata` table with single-row constraint
3. Create database indexes for performance
4. Add migration logic to handle existing databases

**Acceptance Criteria**:
- [ ] `courses` table includes `updated_at` and `last_synced_at` TEXT columns
- [ ] `sync_metadata` table created with CHECK constraint (id = 1)
- [ ] Indexes created on `course_id`, `last_synced_at`, `department`, `level`
- [ ] Migration function handles existing databases without errors
- [ ] Database initializes successfully on fresh install

**Requirements Implemented**: FR-1, FR-2, NFR-2

---

**_Prompt**:
```
Implement the task for spec course-data-caching. First read the spec workflow guide, then implement the task:

Role: You are a Rust database engineer specializing in SQLite and sqlx.

Task: Extend the database schema in `apps/ocw-offline/src-tauri/src/db.rs` to support course caching with sync metadata tracking.

Context:
- Read `design.md` sections "Database Design" and "Migration Strategy"
- The existing `courses` table is defined in `db.rs` at lines 34-51
- The `init_db` function initializes tables

Changes Required:
1. Modify the CREATE TABLE statement for `courses` to add:
   - `updated_at TEXT DEFAULT CURRENT_TIMESTAMP`
   - `last_synced_at TEXT DEFAULT CURRENT_TIMESTAMP`

2. Add new `sync_metadata` table after `course_content` table:
   ```sql
   CREATE TABLE IF NOT EXISTS sync_metadata (
       id INTEGER PRIMARY KEY CHECK (id = 1),
       last_sync_timestamp TEXT NOT NULL,
       sync_status TEXT NOT NULL CHECK (sync_status IN ('success', 'failed', 'in_progress')),
       total_courses INTEGER NOT NULL DEFAULT 0,
       error_message TEXT,
       created_at TEXT DEFAULT CURRENT_TIMESTAMP,
       updated_at TEXT DEFAULT CURRENT_TIMESTAMP
   )
   ```

3. Create indexes after table creation:
   ```sql
   CREATE INDEX IF NOT EXISTS idx_courses_course_id ON courses(course_id);
   CREATE INDEX IF NOT EXISTS idx_courses_last_synced ON courses(last_synced_at);
   CREATE INDEX IF NOT EXISTS idx_courses_department ON courses(department);
   CREATE INDEX IF NOT EXISTS idx_courses_level ON courses(level);
   ```

4. Create a migration function `migrate_db_v2` (see design.md "Migration Strategy")

Restrictions:
- Do NOT modify existing Course or CourseContent struct definitions yet
- Do NOT remove any existing table columns
- Use `sqlx::query().execute()` pattern consistently
- Use `CREATE TABLE IF NOT EXISTS` and `CREATE INDEX IF NOT EXISTS`

_Leverage:
- Existing `init_db()` function pattern in `db.rs:31-72`
- SQLite ALTER TABLE syntax for migrations

_Requirements: FR-1, FR-2, NFR-2, NFR-5

Success Criteria:
- Database initializes without errors
- New columns exist in courses table
- sync_metadata table exists with correct schema
- Indexes are created
- Migration works on existing databases

Instructions:
1. Edit `.spec-workflow/specs/course-data-caching/tasks.md`
2. Change this task status from `[ ]` to `[-]`
3. Implement the changes
4. Test with `cargo build` in src-tauri directory
5. Change task status from `[-]` to `[x]`
```

---

## Task 2: Add Database Models and Operations

**Status**: `[x]`

**Files**:
- `apps/ocw-offline/src-tauri/src/db.rs`

**Description**:
Add Rust structs and database functions to support sync metadata and course upsert operations.

**Changes**:
1. Create `SyncMetadata` struct with serde derives
2. Implement `get_sync_metadata()` function
3. Implement `update_sync_metadata()` function
4. Implement `upsert_courses()` function for batch insert/update
5. Update `get_all_courses()` to include new fields

**Acceptance Criteria**:
- [ ] `SyncMetadata` struct matches database schema
- [ ] `get_sync_metadata()` returns `Option<SyncMetadata>`
- [ ] `update_sync_metadata()` upserts to single-row table
- [ ] `upsert_courses()` handles batch operations in transaction
- [ ] Functions compile without errors

**Requirements Implemented**: FR-1, FR-2, NFR-1, NFR-2

---

**_Prompt**:
```
Implement the task for spec course-data-caching. First read the spec workflow guide, then implement the task:

Role: You are a Rust backend engineer expert in sqlx and async database operations.

Task: Add database models and CRUD operations for sync metadata and course upsert functionality in `apps/ocw-offline/src-tauri/src/db.rs`.

Context:
- Read `design.md` section "Database Operations"
- The existing Course struct is at `db.rs:5-17`
- The existing functions use sqlx query pattern

Changes Required:
1. Add new SyncMetadata struct after CourseContent (around line 30):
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
   ```

2. Add `get_sync_metadata()` function (see design.md for implementation)

3. Add `update_sync_metadata()` function with upsert logic (see design.md)

4. Add `upsert_courses()` function that:
   - Takes `&[scraper::CourseInfo]` as parameter
   - Uses transaction for atomicity
   - INSERT ... ON CONFLICT DO UPDATE pattern
   - Updates all fields including timestamps

Restrictions:
- Do NOT modify existing `insert_course()` or `get_all_courses()` functions
- Use transactions for batch operations
- All functions must be async
- Use proper error handling with `Result<T>` and `?` operator
- Import scraper::CourseInfo for upsert_courses parameter

_Leverage:
- Existing `insert_course()` function pattern at `db.rs:74-92`
- Existing `get_all_courses()` function at `db.rs:94-100`
- Use `sqlx::query_as` for SELECT queries with FromRow
- Use `pool.begin()` for transactions

_Requirements: FR-1, FR-2, FR-4, NFR-1, NFR-2

Success Criteria:
- All new functions compile without errors
- SyncMetadata struct derives all required traits
- upsert_courses uses transactions
- Functions follow existing code style
- Proper error propagation with Result and ?

Instructions:
1. Edit `.spec-workflow/specs/course-data-caching/tasks.md`
2. Change this task status from `[ ]` to `[-]`
3. Implement the changes
4. Run `cargo check` in src-tauri to verify compilation
5. Change task status from `[-]` to `[x]`
```

---

## Task 3: Implement Backend Tauri Commands

**Status**: `[x]`

**Files**:
- `apps/ocw-offline/src-tauri/src/lib.rs`

**Description**:
Add new Tauri commands to expose caching functionality to frontend.

**Changes**:
1. Add `load_cached_courses` command
2. Add `save_courses` command
3. Add `get_sync_metadata` command
4. Add `check_and_auto_sync` command with background task
5. Add `manual_sync_courses` command
6. Register all new commands in `invoke_handler`

**Acceptance Criteria**:
- [ ] All 5 commands implemented as async functions
- [ ] Commands use AppState properly
- [ ] Background sync spawns tokio task
- [ ] Error handling returns user-friendly messages
- [ ] Commands registered in invoke_handler macro
- [ ] Code compiles without errors

**Requirements Implemented**: FR-3, FR-4, FR-5, NFR-1, NFR-3

---

**_Prompt**:
```
Implement the task for spec course-data-caching. First read the spec workflow guide, then implement the task:

Role: You are a Tauri backend engineer expert in IPC and async Rust.

Task: Implement 5 new Tauri commands in `apps/ocw-offline/src-tauri/src/lib.rs` to expose course caching functionality to the frontend.

Context:
- Read `design.md` section "Tauri Commands" for detailed implementations
- Existing commands are at `lib.rs:14-86`
- The invoke_handler is at `lib.rs:100-106`
- AppState is defined at `lib.rs:9-12`

Changes Required:
1. Import required dependencies at top:
   ```rust
   use chrono;
   use futures;
   ```

2. Add 5 new async functions with #[tauri::command] attribute:
   - `load_cached_courses()` - calls db::get_all_courses()
   - `save_courses(courses: Vec<scraper::CourseInfo>)` - calls db::upsert_courses()
   - `get_sync_metadata()` - calls db::get_sync_metadata()
   - `check_and_auto_sync()` - checks staleness and spawns background sync
   - `manual_sync_courses()` - immediate sync, blocking

3. Implement background sync helper function `perform_background_sync()` (see design.md)

4. Add all 5 commands to `invoke_handler!` macro at line 100-106

All command implementations are provided in design.md "Tauri Commands" section.

Restrictions:
- Do NOT modify existing commands
- Follow existing error handling pattern: `Result<T, String>`
- Use `.map_err(|e| e.to_string())?` for error conversion
- Background tasks must use `tokio::spawn`
- Must lock AppState mutexes properly

_Leverage:
- Existing command pattern from `download_course` at `lib.rs:53-80`
- Existing state access from `get_all_courses` at `lib.rs:41-51`
- Use `chrono::DateTime::parse_from_rfc3339()` for timestamp parsing
- Use `tokio::spawn()` for background tasks

_Requirements: FR-3, FR-4, FR-5, NFR-1, NFR-3, NFR-4

Success Criteria:
- All 5 commands compile without errors
- Commands properly access AppState
- Error messages are user-friendly (not raw debug output)
- Background sync doesn't block UI
- Commands registered in invoke_handler

Instructions:
1. Edit `.spec-workflow/specs/course-data-caching/tasks.md`
2. Change this task status from `[ ]` to `[-]`
3. Implement the changes
4. Run `cargo check` in src-tauri
5. Test with `cargo build`
6. Change task status from `[-]` to `[x]`
```

---

## Task 4: Create Frontend Types and Hooks

**Status**: `[x]`

**Files**:
- `apps/ocw-offline/src/types.ts`
- `apps/ocw-offline/src/hooks/useCacheStatus.ts` (new file)

**Description**:
Add TypeScript types for sync metadata and create a custom hook for cache status management.

**Changes**:
1. Add `SyncMetadata` interface to types.ts
2. Add `CacheStatus` interface to types.ts
3. Create new `hooks` directory
4. Implement `useCacheStatus` hook with freshness calculation

**Acceptance Criteria**:
- [ ] Types match backend Rust structs
- [ ] `useCacheStatus` hook fetches and calculates freshness
- [ ] Hook returns status, metadata, and refetch function
- [ ] Freshness levels: fresh (<7d), stale (7-14d), very-stale (>14d)
- [ ] TypeScript compiles without errors

**Requirements Implemented**: FR-6, NFR-4

---

**_Prompt**:
```
Implement the task for spec course-data-caching. First read the spec workflow guide, then implement the task:

Role: You are a React/TypeScript frontend engineer expert in hooks and type safety.

Task: Add TypeScript types and implement a custom hook for cache status management.

Context:
- Read `design.md` sections "Updated Types" and "Cache Status Hook"
- Existing types are in `apps/ocw-offline/src/types.ts`
- Need to create new directory `apps/ocw-offline/src/hooks/`

Changes Required:
1. In `apps/ocw-offline/src/types.ts`, add at the end:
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

2. Create directory: `apps/ocw-offline/src/hooks/`

3. Create file: `apps/ocw-offline/src/hooks/useCacheStatus.ts`
   - Full implementation in design.md "Cache Status Hook" section
   - Hook should call `invoke('get_sync_metadata')`
   - Calculate days since sync
   - Determine freshness level based on days
   - Return { status, metadata, refetch }

Restrictions:
- Do NOT modify existing type interfaces
- Use React hooks rules (no conditional calls)
- Handle null metadata case gracefully
- Use proper TypeScript types throughout

_Leverage:
- Use `invoke` from '@tauri-apps/api/core'
- Use React's `useState` and `useEffect` hooks
- JavaScript Date for timestamp calculations
- Existing types pattern from `types.ts`

_Requirements: FR-6, US-5, NFR-4

Success Criteria:
- Types compile without errors
- Hook compiles and follows React hooks rules
- Freshness calculation is correct
- Hook can be imported in components
- Proper error handling in hook

Instructions:
1. Edit `.spec-workflow/specs/course-data-caching/tasks.md`
2. Change this task status from `[ ]` to `[-]`
3. Create the hooks directory
4. Add types to types.ts
5. Create useCacheStatus.ts with full implementation
6. Run `npm run build` to check for TypeScript errors
7. Change task status from `[-]` to `[x]`
```

---

## Task 5: Create Cache Indicator Component

**Status**: `[x]`

**Files**:
- `apps/ocw-offline/src/components/CacheIndicator.tsx` (new file)

**Description**:
Create a UI component to display cache status with color-coded freshness indicator.

**Changes**:
1. Create new CacheIndicator component
2. Use `useCacheStatus` hook
3. Display sync timestamp in relative format
4. Show color-coded freshness indicator
5. Handle empty cache state

**Acceptance Criteria**:
- [ ] Component displays last sync time in human-readable format
- [ ] Color coding: green (fresh), yellow (stale), red (very stale)
- [ ] Shows total course count
- [ ] Shows sync status (in_progress, failed)
- [ ] Gracefully handles no cache case

**Requirements Implemented**: FR-6, US-5, NFR-4

---

**_Prompt**:
```
Implement the task for spec course-data-caching. First read the spec workflow guide, then implement the task:

Role: You are a React frontend engineer expert in UI components and user experience.

Task: Create a CacheIndicator component that displays cache status with visual freshness indicators.

Context:
- Read `design.md` section "Cache Indicator Component"
- Component will be used in CourseBrowser
- Should use the `useCacheStatus` hook from previous task
- Follow existing component patterns from `CourseBrowser.tsx`

Changes Required:
1. Create file: `apps/ocw-offline/src/components/CacheIndicator.tsx`

2. Implement component with:
   - Import `useCacheStatus` hook
   - Use hook to get status and metadata
   - Handle null metadata (no cache) case
   - Display formatted relative time ("2 days ago")
   - Show color-coded left border based on freshness
   - Display course count
   - Show sync status icons

3. Use color scheme:
   - Fresh (<7 days): #4ade80 (green)
   - Stale (7-14 days): #fbbf24 (yellow)
   - Very stale (>14 days): #ef4444 (red)

Full implementation provided in design.md "Cache Indicator Component" section.

Restrictions:
- Use inline styles (no external CSS) following project pattern
- Use CSS variables (var(--bg-secondary), var(--text-primary))
- Follow existing component structure pattern
- Export component with named export: `export function CacheIndicator()`

_Leverage:
- `useCacheStatus` hook from previous task
- Intl.RelativeTimeFormat for "2 days ago" formatting
- Existing component patterns from `CourseBrowser.tsx`
- CSS variables from `App.css`

_Requirements: FR-6, US-5, NFR-4

Success Criteria:
- Component renders without errors
- Displays appropriate message when no cache
- Shows color-coded freshness indicator
- Relative time formatting works correctly
- Component matches design spec styling

Instructions:
1. Edit `.spec-workflow/specs/course-data-caching/tasks.md`
2. Change this task status from `[ ]` to `[-]`
3. Create CacheIndicator.tsx file
4. Implement full component from design.md
5. Test component compiles: `npm run build`
6. Change task status from `[-]` to `[x]`
```

---

## Task 6: Update CourseBrowser Component

**Status**: `[x]`

**Files**:
- `apps/ocw-offline/src/components/CourseBrowser.tsx`

**Description**:
Modify CourseBrowser to load cached courses on startup, check for auto-sync, and support manual refresh.

**Changes**:
1. Add CacheIndicator component to UI
2. Add `loadCachedCourses` function using new Tauri command
3. Add `checkAutoSync` function
4. Add `handleManualRefresh` function
5. Add useEffect to call both on mount
6. Replace "Fetch Courses" button with "Refresh Courses"

**Acceptance Criteria**:
- [ ] Cached courses load automatically on component mount
- [ ] Auto-sync check runs on startup
- [ ] Manual refresh button works
- [ ] CacheIndicator displays at top of component
- [ ] Loading states handled properly
- [ ] Error handling for all operations

**Requirements Implemented**: FR-3, FR-4, FR-5, US-1, US-4, US-6, US-7

---

**_Prompt**:
```
Implement the task for spec course-data-caching. First read the spec workflow guide, then implement the task:

Role: You are a React frontend engineer expert in component integration and state management.

Task: Update the CourseBrowser component to integrate course caching functionality with auto-load and manual refresh.

Context:
- Read `design.md` section "Updated CourseBrowser Component"
- Existing CourseBrowser is at `apps/ocw-offline/src/components/CourseBrowser.tsx`
- Component currently has a "Fetch Courses" button that calls API
- Need to add automatic cache loading and background sync

Changes Required:
1. Add imports:
   ```typescript
   import { CacheIndicator } from './CacheIndicator';
   import { useCacheStatus } from '../hooks/useCacheStatus';
   ```

2. Add `useCacheStatus` hook:
   ```typescript
   const { refetch: refetchMetadata } = useCacheStatus();
   ```

3. Add three new functions:
   - `loadCachedCourses()` - calls `invoke('load_cached_courses')`
   - `checkAutoSync()` - calls `invoke('check_and_auto_sync')` then refreshes
   - `handleManualRefresh()` - calls `invoke('manual_sync_courses')` with loading state

4. Modify existing `fetchCourses` function:
   - After successful fetch, call `invoke('save_courses', { courses })`
   - Then call `loadCachedCourses()` and `refetchMetadata()`

5. Add useEffect for auto-loading:
   ```typescript
   useEffect(() => {
     loadCachedCourses();
     checkAutoSync();
   }, []);
   ```

6. Update UI:
   - Add `<CacheIndicator />` after the h2 heading
   - Change "Fetch Courses" button to "🔄 Refresh Courses"
   - Call `handleManualRefresh` instead of `fetchCourses`
   - Keep existing fetchCourses for backward compatibility

See design.md "Updated CourseBrowser Component" for full implementation.

Restrictions:
- Do NOT remove existing fetchCourses functionality
- Do NOT modify filter logic
- Do NOT modify course card rendering
- Maintain existing error handling patterns
- Use async/await for all invoke calls

_Leverage:
- Existing `invoke` usage at line 27
- Existing state hooks (loading, error, courses)
- Existing `fetchCourses` function at line 12-23
- CacheIndicator component from previous task
- useCacheStatus hook from previous task

_Requirements: FR-3, FR-4, FR-5, US-1, US-4, US-6, US-7, NFR-1, NFR-4

Success Criteria:
- Component loads cached courses on mount
- Auto-sync check runs on startup
- Manual refresh button triggers sync
- CacheIndicator displays properly
- All async operations have proper error handling
- Loading states work correctly
- TypeScript compiles without errors

Instructions:
1. Edit `.spec-workflow/specs/course-data-caching/tasks.md`
2. Change this task status from `[ ]` to `[-]`
3. Modify CourseBrowser.tsx with all changes
4. Test component compiles: `npm run build`
5. Test in dev mode: `npm run tauri:dev`
6. Verify cache loads automatically
7. Verify refresh button works
8. Change task status from `[-]` to `[x]`
```

---

## Task 7: Update App Initialization

**Status**: `[x]`

**Files**:
- `apps/ocw-offline/src/main.tsx`

**Description**:
Ensure database is initialized before app renders to support cache loading on startup.

**Changes**:
1. Call `init_app` Tauri command before rendering
2. Add loading state during initialization
3. Handle initialization errors gracefully

**Acceptance Criteria**:
- [ ] Database initialized before React app renders
- [ ] Loading screen shown during init
- [ ] Errors displayed if init fails
- [ ] App only renders after successful init

**Requirements Implemented**: FR-3, NFR-3

---

**_Prompt**:
```
Implement the task for spec course-data-caching. First read the spec workflow guide, then implement the task:

Role: You are a React frontend engineer expert in application initialization and lifecycle management.

Task: Update the app entry point to initialize the database before rendering the main app.

Context:
- Current main.tsx at `apps/ocw-offline/src/main.tsx` renders immediately
- Database init command exists: `init_app`
- Need to call init before React app renders to ensure cache is available

Changes Required:
1. Modify `apps/ocw-offline/src/main.tsx`:

2. Add initialization logic before ReactDOM.createRoot:
   ```typescript
   import { invoke } from '@tauri-apps/api/core';

   async function initializeApp() {
     try {
       await invoke('init_app');
       return true;
     } catch (error) {
       console.error('Failed to initialize app:', error);
       return false;
     }
   }

   initializeApp().then((success) => {
     if (success) {
       ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
         <React.StrictMode>
           <ThemeProvider>
             <App />
           </ThemeProvider>
         </React.StrictMode>,
       );
     } else {
       document.getElementById("root")!.innerHTML =
         '<div style="padding: 20px; color: red;">Failed to initialize database. Please restart the app.</div>';
     }
   });
   ```

Restrictions:
- Do NOT remove React.StrictMode
- Do NOT remove ThemeProvider
- Keep existing structure, just add init before render
- Error message should be user-friendly

_Leverage:
- Existing invoke import pattern
- Current ReactDOM.createRoot call at line 6-12
- Async/await pattern

_Requirements: FR-3, NFR-3, NFR-4

Success Criteria:
- init_app called before React renders
- App renders only after successful init
- Error shown if init fails
- TypeScript compiles without errors

Instructions:
1. Edit `.spec-workflow/specs/course-data-caching/tasks.md`
2. Change this task status from `[ ]` to `[-]`
3. Modify main.tsx
4. Test with `npm run build`
5. Test in dev: `npm run tauri:dev`
6. Verify database initializes
7. Change task status from `[-]` to `[x]`
```

---

## Task 8: Add Integration Tests

**Status**: `[x]`

**Files**:
- `apps/ocw-offline/src-tauri/src/db.rs` (add test module)

**Description**:
Add Rust unit tests for database operations to ensure correctness.

**Changes**:
1. Add `#[cfg(test)]` module to db.rs
2. Write test for `upsert_courses` (insert and update)
3. Write test for `sync_metadata` operations
4. Write test for migration logic

**Acceptance Criteria**:
- [ ] At least 3 test functions implemented
- [ ] Tests use in-memory SQLite (`:memory:`)
- [ ] Tests verify upsert doesn't create duplicates
- [ ] Tests verify sync_metadata single-row constraint
- [ ] All tests pass with `cargo test`

**Requirements Implemented**: NFR-2, NFR-3

---

**_Prompt**:
```
Implement the task for spec course-data-caching. First read the spec workflow guide, then implement the task:

Role: You are a Rust testing engineer expert in database testing and async Rust.

Task: Add comprehensive unit tests for the database operations in `apps/ocw-offline/src-tauri/src/db.rs`.

Context:
- Read `design.md` section "Testing Strategy" → "Unit Tests"
- Tests should use in-memory SQLite database
- Need to test upsert logic ensures no duplicates
- Need to test sync_metadata operations

Changes Required:
1. At end of `apps/ocw-offline/src-tauri/src/db.rs`, add:
   ```rust
   #[cfg(test)]
   mod tests {
       use super::*;

       async fn setup_test_db() -> SqlitePool {
           let pool = SqlitePool::connect("sqlite::memory:").await.unwrap();
           init_db("").await.unwrap(); // This won't work - need to use pool directly

           // Create tables manually
           sqlx::query("/* CREATE TABLE statements */")
               .execute(&pool)
               .await
               .unwrap();

           pool
       }

       #[tokio::test]
       async fn test_upsert_courses_no_duplicates() {
           let pool = setup_test_db().await;

           let courses = vec![
               scraper::CourseInfo {
                   course_id: "6.001".to_string(),
                   title: "Intro to CS".to_string(),
                   department: "EECS".to_string(),
                   level: "Undergraduate".to_string(),
                   url: "https://...".to_string(),
                   description: None,
               }
           ];

           // Insert once
           let count1 = upsert_courses(&pool, &courses).await.unwrap();
           assert_eq!(count1, 1);

           // Insert same course again
           let count2 = upsert_courses(&pool, &courses).await.unwrap();
           assert_eq!(count2, 1);

           // Verify only 1 course in DB
           let all = get_all_courses(&pool).await.unwrap();
           assert_eq!(all.len(), 1);
       }

       #[tokio::test]
       async fn test_sync_metadata_single_row() {
           let pool = setup_test_db().await;

           update_sync_metadata(&pool, "success", 100, None).await.unwrap();
           let meta1 = get_sync_metadata(&pool).await.unwrap().unwrap();
           assert_eq!(meta1.total_courses, 100);

           update_sync_metadata(&pool, "success", 200, None).await.unwrap();
           let meta2 = get_sync_metadata(&pool).await.unwrap().unwrap();
           assert_eq!(meta2.total_courses, 200);

           // Should still be single row
           let all_meta = sqlx::query("SELECT COUNT(*) as count FROM sync_metadata")
               .fetch_one(&pool)
               .await
               .unwrap();
           // Verify count is 1
       }

       #[tokio::test]
       async fn test_upsert_updates_timestamp() {
           let pool = setup_test_db().await;

           // Similar test to verify updated_at changes on upsert
       }
   }
   ```

2. Implement 3 tests:
   - `test_upsert_courses_no_duplicates` - verifies ON CONFLICT works
   - `test_sync_metadata_single_row` - verifies upsert maintains single row
   - `test_upsert_updates_timestamp` - verifies timestamps update

Restrictions:
- Use `#[tokio::test]` for async tests
- Use in-memory database (`:memory:`)
- Do NOT use actual database file
- Clean pattern: setup → act → assert

_Leverage:
- tokio test macro for async tests
- SqlitePool::connect for in-memory DB
- Existing function implementations
- scraper::CourseInfo struct

_Requirements: NFR-2, NFR-3

Success Criteria:
- At least 3 tests implemented
- Tests compile and pass
- Tests use in-memory database
- Tests verify correctness of upsert and metadata logic
- Run successfully with: `cd apps/ocw-offline/src-tauri && cargo test`

Instructions:
1. Edit `.spec-workflow/specs/course-data-caching/tasks.md`
2. Change this task status from `[ ]` to `[-]`
3. Add test module to db.rs
4. Implement all 3 test functions
5. Run `cargo test` in src-tauri directory
6. Ensure all tests pass
7. Change task status from `[-]` to `[x]`
```

---

## Task Summary

**Total Tasks**: 8

**Estimated Effort**:
- Task 1 (Database Schema): 2 hours
- Task 2 (Database Operations): 3 hours
- Task 3 (Tauri Commands): 4 hours
- Task 4 (Types & Hooks): 2 hours
- Task 5 (Cache Indicator): 1.5 hours
- Task 6 (Update Browser): 2 hours
- Task 7 (App Init): 1 hour
- Task 8 (Tests): 2 hours

**Total**: ~17.5 hours

**Dependencies**:
- Task 2 depends on Task 1 (needs schema)
- Task 3 depends on Task 2 (needs DB functions)
- Task 5 depends on Task 4 (needs hook)
- Task 6 depends on Tasks 3, 4, 5 (needs all frontend pieces)
- Task 7 can be done independently
- Task 8 depends on Tasks 1-2 (needs DB code to test)

**Implementation Order**:
1. Task 1: Database Schema
2. Task 2: Database Operations
3. Task 8: Tests (validate Tasks 1-2)
4. Task 3: Backend Commands
5. Task 4: Types & Hooks
6. Task 5: Cache Indicator
7. Task 6: Update Browser
8. Task 7: App Initialization

---

## Post-Implementation Checklist

After completing all tasks:

- [ ] All TypeScript compiles without errors: `npm run build`
- [ ] All Rust code compiles: `cargo build` in src-tauri
- [ ] All tests pass: `cargo test` in src-tauri
- [ ] App runs in dev mode: `npm run tauri:dev`
- [ ] Database initializes on first launch
- [ ] Cached courses load automatically
- [ ] Manual refresh button works
- [ ] Cache indicator shows correct freshness
- [ ] Background sync triggers after 7 days
- [ ] Offline mode works (browse cached courses)
- [ ] Error states handled gracefully

---

## Notes

- Remember to run database migrations on existing installations
- Test with both empty database (first launch) and populated database
- Verify performance with 2000+ courses
- Check memory usage during background sync
- Test all three freshness levels (fresh, stale, very-stale)
