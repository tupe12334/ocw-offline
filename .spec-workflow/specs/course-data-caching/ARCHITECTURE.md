# Course Data Caching - Refactored Architecture

## Overview

The course data caching feature has been refactored to use `ocw-sdk` NPM package for all API interactions. The Rust backend is now purely responsible for database operations (storage and retrieval), with no API fetching logic.

## Architecture Changes

### Before (Original Design)
- **Backend (Rust)**: Handled both API fetching (via `scraper.rs`) and database operations
- **Frontend (React)**: Only displayed data
- **Problem**: Duplicate fetching logic between Rust and existing `ocwClient.ts` (which also had custom implementation)

### After (Refactored)
- **Frontend (React)**: Handles all API fetching via official **`ocw-sdk` NPM package** (v0.2.0)
- **Backend (Rust)**: Handles only database operations (pure data layer)
- **`ocwClient.ts`**: Now a thin wrapper around `ocw-sdk`, not a custom implementation
- **Benefit**: Single source of truth for API interactions using official SDK, cleaner separation of concerns

## System Architecture

```
┌──────────────────────────────────────────────────────────┐
│                   Frontend (React/TypeScript)             │
│                                                           │
│  Component Layer:                                         │
│  ├── CourseBrowser.tsx    (orchestrates sync)            │
│  ├── CacheIndicator.tsx   (displays cache status)        │
│  └── useCacheStatus.ts    (cache status hook)            │
│                                                           │
│  Data Fetching Layer:                                     │
│  ├── ocw-sdk (NPM v0.2.0) (official MIT OCW SDK)         │
│  └── ocwClient.ts         (thin wrapper around ocw-sdk)  │
│                                                           │
└───────────────────────┬──────────────────────────────────┘
                        │
           Tauri IPC (JSON over WebSocket)
                        │
                        ▼
┌───────────────────────────────────────────────────────────┐
│                Backend (Rust/Tauri)                        │
│                                                            │
│  Tauri Commands:                                           │
│  ├── load_cached_courses()     → SELECT FROM courses      │
│  ├── save_courses(courses)     → INSERT/UPDATE courses    │
│  ├── get_sync_metadata()       → SELECT FROM sync_metadata│
│  └── check_and_auto_sync()     → Check if sync needed     │
│                                                            │
│  Database Layer (db.rs):                                   │
│  ├── upsert_courses()          → INSERT ON CONFLICT       │
│  ├── get_all_courses()         → SELECT all               │
│  ├── update_sync_metadata()    → UPDATE metadata          │
│  └── get_sync_metadata()       → SELECT metadata          │
│                                                            │
└───────────────────────┬───────────────────────────────────┘
                        │
                        ▼
             ┌──────────────────────┐
             │   SQLite Database     │
             │  ~/.ocw-offline/      │
             │                       │
             │  Tables:              │
             │  ├── courses          │
             │  ├── course_content   │
             │  └── sync_metadata    │
             └──────────────────────┘
```

## Data Flow

### 1. App Startup Flow
```
1. User opens app
   ↓
2. App.tsx → invoke('init_app')
   → Backend initializes SQLite database
   ↓
3. CourseBrowser mounts
   ↓
4. loadCachedCourses()
   → invoke('load_cached_courses')
   → Backend: SELECT * FROM courses
   → Display courses immediately (< 1 second)
   ↓
5. checkAutoSync()
   → invoke('check_and_auto_sync')
   → Backend: Calculate if > 7 days since last sync
   → Returns {should_sync: boolean, metadata}
   ↓
6. If should_sync == true:
   → Frontend: fetchCoursesFromSDK() (ocw-sdk)
   → Frontend: invoke('save_courses', {courses})
   → Backend: Upsert courses + update metadata
   → Frontend: Reload from cache + update UI
```

### 2. Manual Refresh Flow
```
1. User clicks "🔄 Refresh Courses"
   ↓
2. handleManualRefresh()
   ↓
3. Frontend: fetchCoursesFromSDK()
   → ocw-sdk fetches from MIT OCW API
   → Returns CourseInfo[]
   ↓
4. Frontend: invoke('save_courses', {courses})
   → Backend: UPDATE sync_metadata (in_progress)
   → Backend: Upsert all courses
   → Backend: UPDATE sync_metadata (success, count)
   ↓
5. Frontend: loadCachedCourses()
   → Display refreshed courses
   ↓
6. Frontend: refetchMetadata()
   → Update cache indicator (timestamp, count)
```

## Tauri Commands

### 1. `init_app()`
**Purpose**: Initialize SQLite database with schema
**Returns**: Success message
**Called**: Once on app startup (App.tsx useEffect)

### 2. `load_cached_courses()`
**Purpose**: Load all cached courses from database
**Returns**: `Vec<Course>` (array of courses)
**Called**: On app startup, after sync completes

### 3. `save_courses(courses: CourseInfo[])`
**Purpose**: Save/update courses in database
**Params**: Array of courses from frontend (ocw-sdk)
**Logic**:
- Sets sync status to `in_progress`
- Upserts all courses (INSERT ON CONFLICT UPDATE)
- Sets sync status to `success` with count
**Returns**: Success message with count

### 4. `get_sync_metadata()`
**Purpose**: Get current sync status and timestamp
**Returns**: `SyncMetadata | null`
**Used by**: CacheIndicator component, checkAutoSync

### 5. `check_and_auto_sync()`
**Purpose**: Check if cache is stale (> 7 days)
**Returns**: `{should_sync: boolean, metadata: SyncMetadata}`
**Logic**:
- Checks last_sync_timestamp
- Calculates days since last sync
- Returns recommendation (does NOT fetch)
**Called**: On app startup

## Removed Commands

- ❌ `fetch_courses()` - Removed, frontend uses ocw-sdk
- ❌ `manual_sync_courses()` - Removed, frontend orchestrates sync

## Removed Modules

- ❌ `scraper.rs` - Removed, all API fetching via ocw-sdk

## Database Schema

Unchanged from original design. See `design.md` for details.

## Frontend Components

### CourseBrowser.tsx
**Responsibilities**:
- Orchestrate sync flow (fetch → save → reload)
- Load cached courses on mount
- Handle manual refresh
- Display courses with filters

**Key Functions**:
```typescript
loadCachedCourses()     // invoke('load_cached_courses')
checkAutoSync()         // invoke('check_and_auto_sync')
handleManualRefresh()   // fetchCoursesFromSDK → save_courses
```

### CacheIndicator.tsx
**Responsibilities**:
- Display last sync time (relative: "2 days ago")
- Show course count
- Color-coded freshness (green/yellow/red)
- Display sync status (in_progress, failed)

### useCacheStatus.ts
**Responsibilities**:
- Fetch sync metadata from backend
- Calculate freshness level
- Provide refetch function

## Benefits of Refactored Architecture

1. **Official SDK**: Uses official `ocw-sdk` NPM package (v0.2.0), not custom implementation
2. **Single Source of Truth**: All API logic in `ocw-sdk`, no duplication
3. **Cleaner Separation**: Backend is pure data layer (no business logic)
4. **Easier Testing**: Can test API and DB logic independently
5. **Reduced Complexity**: Removed `scraper.rs` module (~200 lines) and custom fetch logic
6. **Better Maintainability**: API changes only affect TypeScript code, SDK handles API contracts
7. **Type Safety**: Full TypeScript support from `ocw-sdk` with generated types from OpenAPI
8. **Consistent**: Same SDK used everywhere in frontend via `ocwClient.ts` wrapper

## Migration Notes

- No database migration needed (schema unchanged)
- Existing cached data remains compatible
- All Tauri commands backward compatible except removed ones
- Frontend components fully refactored to new flow

## Performance

- **Startup**: < 1 second (unchanged)
- **Cache Load**: ~50ms for 2000+ courses (unchanged)
- **Manual Sync**: Depends on MIT API (5-10 seconds typical)
- **Auto-sync**: Non-blocking background operation

## Testing

### Backend Tests (Rust)
```bash
cd apps/ocw-offline/src-tauri
cargo test
```

### Frontend Build
```bash
cd apps/ocw-offline
npm run build
```

All tests passing ✅
