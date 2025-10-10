# Requirements: Course Data Caching

## Overview

Implement persistent course catalog caching to reduce network requests, improve app startup performance, and provide a better offline experience. Course data will be stored locally in SQLite and automatically refreshed on a weekly schedule, with manual refresh capability.

## Problem Statement

Currently, the application fetches the complete MIT OCW course catalog from the API every time the user clicks "Fetch Courses". This approach has several drawbacks:

1. **Performance**: Fetching thousands of courses takes time and bandwidth
2. **User Experience**: Users must manually fetch courses each session
3. **Offline Limitations**: No course data available without internet
4. **API Load**: Unnecessary load on MIT's servers for unchanged data
5. **Data Costs**: Redundant data transfer for users with limited connectivity

## Goals

1. **Improve Startup Time**: Display cached courses immediately on app launch
2. **Reduce Network Usage**: Minimize API calls to MIT OCW servers
3. **Enable Offline Browsing**: Allow course browsing without internet connection
4. **Keep Data Fresh**: Automatically update course catalog weekly
5. **User Control**: Provide manual refresh option for immediate updates

## User Stories

### US-1: Automatic Course Loading on Startup
**As a** user
**When** I open the application
**Then** the app shall display previously cached courses immediately without requiring manual fetch

**Acceptance Criteria**:
- Courses display within 1 second on app startup (if cache exists)
- UI indicates data is loaded from cache
- UI shows last sync timestamp
- No network request made on initial load

### US-2: Persist Fetched Course Data
**As a** user
**When** I fetch courses from MIT OCW
**Then** the system shall save all course data to the local database for future use

**Acceptance Criteria**:
- All course fields (course_id, title, department, level, URL, description) are persisted
- Existing courses are updated, not duplicated
- Save operation completes within 2 seconds for 2000+ courses
- User receives confirmation when save completes

### US-3: Automatic Weekly Refresh
**As a** user
**When** more than 7 days have passed since the last course data sync
**Then** the system shall automatically fetch fresh course data from MIT OCW in the background

**Acceptance Criteria**:
- Background sync occurs only when last sync > 7 days ago
- Sync happens automatically on app startup (non-blocking)
- User is notified when background sync starts and completes
- Failed syncs retry once, then alert user
- Sync respects user's network preferences (if implemented)

### US-4: Manual Refresh Trigger
**As a** user
**When** I click a "Refresh Courses" button
**Then** the system shall fetch the latest course data from MIT OCW regardless of last sync time

**Acceptance Criteria**:
- Manual refresh button is clearly labeled and accessible
- Button shows loading state during refresh
- User can cancel in-progress refresh
- Success/failure notification displayed
- Timestamp updates on successful refresh

### US-5: Cache Metadata Display
**As a** user
**When** I view the course browser
**Then** I shall see information about the cached data (last updated, number of courses, source)

**Acceptance Criteria**:
- Display last sync timestamp in human-readable format ("2 days ago")
- Show total number of courses in cache
- Indicate if data is from cache or fresh fetch
- Display data freshness indicator (green < 7 days, yellow 7-14 days, red > 14 days)

### US-6: Empty Cache Handling
**As a** user
**When** I open the app for the first time (no cached data)
**Then** the system shall automatically fetch course data from MIT OCW

**Acceptance Criteria**:
- Auto-fetch triggered on first app launch
- Loading indicator displayed during initial fetch
- User can cancel initial fetch
- App state is saved after successful initial fetch

### US-7: Offline Browsing
**As a** user
**When** I am offline
**Then** I shall be able to browse and search cached courses

**Acceptance Criteria**:
- All search and filter functions work with cached data
- UI clearly indicates offline mode
- "Refresh" button is disabled or shows offline message
- Course details are fully accessible from cache

## Functional Requirements

### FR-1: Database Schema
**Requirement**: The system shall store course data in SQLite with the following fields:
- `id` (INTEGER PRIMARY KEY)
- `course_id` (TEXT UNIQUE NOT NULL)
- `title` (TEXT NOT NULL)
- `department` (TEXT)
- `level` (TEXT)
- `url` (TEXT)
- `description` (TEXT NULLABLE)
- `last_synced_at` (TIMESTAMP)
- `created_at` (TIMESTAMP)
- `updated_at` (TIMESTAMP)

**Priority**: P0 (Critical)

### FR-2: Sync Metadata Table
**Requirement**: The system shall maintain a sync_metadata table with:
- `id` (INTEGER PRIMARY KEY)
- `last_sync_timestamp` (TIMESTAMP)
- `sync_status` (TEXT: 'success', 'failed', 'in_progress')
- `total_courses` (INTEGER)
- `error_message` (TEXT NULLABLE)

**Priority**: P0 (Critical)

### FR-3: Automatic Startup Load
**Requirement**: When the application starts, the system shall:
1. Check if courses exist in database
2. If yes, load and display cached courses
3. Check if last_sync > 7 days
4. If yes, trigger background sync

**Priority**: P0 (Critical)

### FR-4: Background Sync
**Requirement**: Background sync shall:
1. Run asynchronously without blocking UI
2. Update sync_metadata status to 'in_progress'
3. Fetch all courses from MIT OCW API
4. Upsert courses (update existing, insert new)
5. Update sync_metadata with results
6. Emit event to notify UI of completion

**Priority**: P0 (Critical)

### FR-5: Manual Refresh
**Requirement**: Manual refresh shall:
1. Be triggered by user button click
2. Disable the refresh button during operation
3. Show progress indicator
4. Perform same sync as automatic refresh
5. Re-enable button on completion
6. Display success/error notification

**Priority**: P1 (High)

### FR-6: Data Staleness Detection
**Requirement**: The system shall determine data staleness:
- Fresh: < 7 days since last sync
- Stale: >= 7 days but < 14 days
- Very Stale: >= 14 days

**Priority**: P2 (Medium)

### FR-7: Offline Detection
**Requirement**: The system shall:
1. Detect when network is unavailable
2. Disable refresh functionality
3. Display offline indicator
4. Continue to serve cached data

**Priority**: P2 (Medium)

## Non-Functional Requirements

### NFR-1: Performance
- **Startup Load**: Cached courses shall load within 1 second
- **Save Performance**: Saving 2000+ courses shall complete within 2 seconds
- **Background Sync**: Shall not impact UI responsiveness
- **Query Performance**: Search/filter on cached data shall respond within 100ms

**Priority**: P0 (Critical)

### NFR-2: Data Integrity
- **Atomicity**: Course updates shall be atomic (all or nothing)
- **Consistency**: Database shall never contain partial/corrupted course data
- **Deduplication**: No duplicate course_id entries shall exist

**Priority**: P0 (Critical)

### NFR-3: Reliability
- **Sync Retry**: Failed syncs shall retry once before reporting error
- **Error Recovery**: App shall function with stale cache if sync fails
- **Database Backup**: Database errors shall not crash the application

**Priority**: P1 (High)

### NFR-4: Usability
- **Transparency**: Users shall always know data source (cache vs fresh)
- **Feedback**: All long operations shall show progress indicators
- **Clarity**: Error messages shall be user-friendly and actionable

**Priority**: P1 (High)

### NFR-5: Compatibility
- **Cross-Platform**: Feature shall work on Windows, macOS, and Linux
- **Migration**: Existing databases shall migrate seamlessly to new schema
- **Backward Compatibility**: Schema changes shall not break existing installations

**Priority**: P1 (High)

## Technical Constraints

1. **Database**: Must use existing SQLite (via sqlx)
2. **API**: Must use MIT OCW REST API (https://open.mit.edu/api/v0)
3. **UI Framework**: Must integrate with existing React components
4. **IPC**: Must use Tauri commands for frontend-backend communication
5. **Language**: Rust for backend, TypeScript for frontend

## Dependencies

### External Dependencies
- MIT OCW API availability and stability
- Network connectivity for sync operations
- SQLite database write permissions

### Internal Dependencies
- Existing `db.rs` module (extend with new tables/functions)
- Existing `scraper.rs` or `ocwClient.ts` for API calls
- Existing `CourseBrowser.tsx` component (modify to use cache)

## Out of Scope

1. **Differential Sync**: Only full sync supported (not incremental updates)
2. **Conflict Resolution**: No handling of concurrent sync operations
3. **Multi-User Support**: Single-user local database only
4. **Cloud Sync**: No synchronization across devices
5. **Custom Sync Schedules**: Fixed 7-day interval (not user-configurable)
6. **Course Content Caching**: Only course metadata, not course materials
7. **Analytics**: No tracking of cache hit/miss rates

## Success Metrics

1. **Reduced API Calls**: 90% reduction in API calls during normal usage
2. **Startup Performance**: < 1 second to display courses on subsequent launches
3. **Data Freshness**: 95% of users have data < 7 days old
4. **User Satisfaction**: Positive feedback on improved startup time
5. **Reliability**: < 1% sync failure rate

## Future Enhancements

1. **User-Configurable Sync Interval**: Allow users to set custom refresh periods
2. **Partial Sync**: Only fetch courses modified since last sync
3. **Compression**: Compress course descriptions to save storage
4. **Search Indexing**: Full-text search index for faster queries
5. **Sync on Network Change**: Auto-sync when network becomes available
6. **Batch Operations**: Batch database writes for better performance
