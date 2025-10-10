# Requirements: Filesystem-Based Download State Detection

## Introduction

This feature changes the architectural approach to determining download state from database boolean flags to filesystem-based detection. Instead of storing `downloaded: boolean` in the database and maintaining this state manually, the system will determine if a course or video is downloaded by checking if its files exist in the expected filesystem location.

This approach:
1. **Eliminates state synchronization issues** between database and filesystem
2. **Provides single source of truth** - the filesystem itself
3. **Simplifies state management** - no need to update `downloaded` flags
4. **Enables self-healing** - automatically detects manually deleted or added files
5. **Reduces database complexity** - fewer fields to maintain

**Value Proposition**: Eliminates an entire class of bugs related to state desynchronization, provides more accurate download state, and simplifies the codebase by removing redundant state tracking.

## Alignment with Product Vision

From `product.md`:

> **Core Features - Download Manager**: "Download complete courses with all materials, Track download progress and status, Manage storage and downloaded content"

From `tech.md`:

> **Architecture Pattern**: "Data Storage: SQLite database (via sqlx)" and "**Single Source of Truth**: Filesystem for download state"

Currently, the download state is tracked in two places:
1. **Database**: `courses.downloaded` and `course_content.downloaded` boolean fields
2. **Filesystem**: Actual files at `download_path` and `file_path`

This creates potential for desynchronization where:
- Database says downloaded=true but files are missing (user manually deleted)
- Database says downloaded=false but files exist (manual copy, interrupted update)
- Complex logic needed to keep both in sync during downloads, deletes, and errors

This feature aligns with:
- **Reliability** - Filesystem is always the authoritative source
- **Simplicity** - Single source of truth, no sync logic needed
- **User Experience** - Accurately reflects actual download state
- **Code Quality** - Reduced complexity, fewer bugs

## Problem Statement

### Current Limitations

1. **State Desynchronization**: Database `downloaded` flag can become out-of-sync with actual filesystem
2. **Manual Sync Required**: Every download operation must update both filesystem AND database
3. **Error-Prone**: Incomplete downloads, crashes, or manual file deletion can leave stale database state
4. **No Self-Healing**: System cannot detect when users manually add/remove downloaded files
5. **Redundant Logic**: Complex code to keep database and filesystem synchronized
6. **Migration Complexity**: Existing `downloaded` fields must be deprecated carefully

### Target User Scenarios

**Scenario 1: User Manually Deletes Downloaded Files**
- User navigates to storage folder and deletes a course folder
- **Current**: Database still shows `downloaded=true`, UI incorrectly shows "Downloaded"
- **Desired**: System detects missing files, UI shows "Not Downloaded", allows re-download

**Scenario 2: User Manually Copies Downloaded Course**
- User copies course folder from another machine or backup
- **Current**: Database shows `downloaded=false`, UI shows "Download" button despite files existing
- **Desired**: System detects existing files, UI shows "Downloaded", allows access

**Scenario 3: Download Interrupted by Crash**
- App crashes during download, partial files exist
- **Current**: Database may have inconsistent `downloaded` state
- **Desired**: System detects partial download, offers to resume or re-download

**Scenario 4: Database Corruption or Reset**
- User's database file becomes corrupted and is reset
- **Current**: Loses all download state despite files still existing
- **Desired**: System automatically detects all existing downloaded files and reflects correct state

## Requirements

### REQ-1: Filesystem-Based State Detection for Courses

**User Story**: As a system, I want to determine if a course is downloaded by checking if its download directory and key files exist, so that download state always matches filesystem reality.

#### Acceptance Criteria (EARS Format)

1. WHEN system needs to determine if course is downloaded THEN system SHALL check if `{storage_path}/courses/{course_slug}/` directory exists
2. IF directory exists AND contains expected structure THEN system SHALL consider course downloaded
3. IF directory does not exist OR is empty THEN system SHALL consider course not downloaded
4. WHEN checking download state THEN system SHALL NOT query `courses.downloaded` database field
5. IF course directory exists but is incomplete THEN system SHALL provide download state as "partial" with option to resume
6. WHEN displaying courses list THEN system SHALL compute download state dynamically for each course
7. WHEN user requests course download AND files already exist THEN system SHALL show "Already Downloaded" or "Resume" option

**Priority**: P0 (Critical)

---

### REQ-2: Filesystem-Based State Detection for Videos

**User Story**: As a system, I want to determine if a video is downloaded by checking if its video file exists at the expected path, so that video download state always matches filesystem reality.

#### Acceptance Criteria

1. WHEN system needs to determine if video is downloaded THEN system SHALL check if file exists at `{storage_path}/courses/{course_slug}/videos/{video_filename}.mp4`
2. IF video file exists AND size > 0 THEN system SHALL consider video downloaded
3. IF video file does not exist OR size = 0 THEN system SHALL consider video not downloaded
4. WHEN checking video state THEN system SHALL NOT query `course_content.downloaded` database field
5. IF video file exists but is corrupted THEN system SHALL detect via size check and allow re-download
6. WHEN displaying course videos THEN system SHALL compute download state dynamically for each video
7. WHEN multiple videos exist THEN system SHALL check each video file individually

**Priority**: P0 (Critical)

---

### REQ-3: Deprecate Database `downloaded` Fields

**User Story**: As a developer, I want to deprecate the `downloaded` boolean fields in the database, so that we eliminate redundant state and simplify the codebase.

#### Acceptance Criteria

1. WHEN migrating database THEN system SHALL NOT remove `downloaded` fields (backward compatibility)
2. WHEN saving course or video metadata THEN system SHALL NOT update `downloaded` fields
3. WHEN querying courses or videos THEN system SHALL ignore `downloaded` field values
4. IF existing code references `downloaded` field THEN system SHALL be refactored to use filesystem checks
5. WHEN displaying download state THEN system SHALL compute state dynamically from filesystem
6. IF future migration occurs THEN `downloaded` fields MAY be removed from schema
7. WHEN new courses are inserted THEN `downloaded` field SHALL default to false (ignored value)

**Priority**: P0 (Critical)

---

### REQ-4: Implement Filesystem State Helper Functions

**User Story**: As a developer, I want reusable helper functions to check filesystem download state, so that state detection is consistent across the codebase.

#### Acceptance Criteria

1. WHEN checking course download state THEN system SHALL provide function `is_course_downloaded(storage_path, course_slug) -> bool`
2. WHEN checking video download state THEN system SHALL provide function `is_video_downloaded(file_path) -> bool`
3. WHEN getting course download path THEN system SHALL provide function `get_course_download_path(storage_path, course_slug) -> PathBuf`
4. WHEN checking partial download THEN system SHALL provide function `get_download_completeness(course_path) -> DownloadState` (Complete, Partial, None)
5. WHEN validating downloaded content THEN system SHALL check directory structure and key files
6. IF filesystem check fails (permissions, I/O error) THEN function SHALL return false (safe default)
7. WHEN multiple components need state THEN all SHALL use these shared helper functions

**Priority**: P0 (Critical)

---

### REQ-5: Update Frontend to Use Filesystem-Based State

**User Story**: As a user viewing the course browser, I want to see accurate download status based on what files actually exist, so that the UI reflects filesystem reality.

#### Acceptance Criteria

1. WHEN frontend displays course list THEN backend SHALL compute `downloaded` status from filesystem
2. WHEN course is downloaded THEN UI SHALL immediately reflect state without database update
3. WHEN user deletes files manually THEN UI SHALL reflect "Not Downloaded" on next view
4. IF backend sends course data THEN response SHALL include computed `downloaded` field (not from DB)
5. WHEN displaying download button THEN UI SHALL show correct action ("Download", "Re-download", "Resume")
6. IF user refreshes courses THEN download state SHALL be recomputed from filesystem
7. WHEN checking individual video status THEN backend SHALL check each video file existence

**Priority**: P1 (High)

---

### REQ-6: Remove State Update Logic from Download Operations

**User Story**: As a developer maintaining download logic, I want to remove all database `downloaded` field updates, so that download operations only modify the filesystem.

#### Acceptance Criteria

1. WHEN course download completes THEN system SHALL NOT call `mark_course_downloaded()` to update database
2. WHEN video download completes THEN system SHALL NOT call `update_video_download_status()` to set `downloaded=true`
3. WHEN downloading files THEN system SHALL ONLY write to filesystem (no database state updates)
4. IF download fails THEN system SHALL clean up partial files (no database state to revert)
5. WHEN download completes THEN system SHALL store `download_path` metadata but NOT `downloaded` flag
6. IF existing functions update `downloaded` field THEN those updates SHALL be removed
7. WHEN refactoring THEN ensure all download paths eliminate state updates

**Priority**: P0 (Critical)

---

### REQ-7: Handle Edge Cases and Error Conditions

**User Story**: As a system, I need to handle edge cases in filesystem-based state detection robustly, so that the system behaves predictably in all scenarios.

#### Acceptance Criteria

1. WHEN file check encounters permissions error THEN system SHALL treat as "not downloaded" and log warning
2. WHEN file check encounters I/O error THEN system SHALL retry once before returning "not downloaded"
3. IF course directory exists but is empty THEN system SHALL treat as "not downloaded" and offer cleanup
4. IF video file exists with zero bytes THEN system SHALL treat as "not downloaded" (failed download)
5. WHEN checking symlinks THEN system SHALL follow symlink to actual file
6. IF filesystem is unavailable (network drive disconnected) THEN system SHALL gracefully show "Unknown" state
7. WHEN multiple concurrent state checks occur THEN system SHALL cache results for 1 second to reduce I/O

**Priority**: P1 (High)

---

### REQ-8: Migration Path for Existing Installations

**User Story**: As an existing user upgrading to this version, I want my downloaded courses to be detected automatically, so that I don't lose my download state.

#### Acceptance Criteria

1. WHEN user upgrades to new version THEN system SHALL preserve existing `download_path` fields in database
2. WHEN determining download state THEN system SHALL check filesystem at `download_path` location
3. IF `download_path` is set AND files exist THEN system SHALL show course as downloaded
4. IF `download_path` is set BUT files missing THEN system SHALL show as "not downloaded"
5. WHEN migrating THEN system SHALL NOT delete or modify existing `downloaded` field values (keep for rollback)
6. IF user downgrades version THEN old `downloaded` fields SHALL still exist in database
7. WHEN migration completes THEN no user action SHALL be required to restore download state

**Priority**: P0 (Critical)

---

## Non-Functional Requirements

### NFR-1: Performance

- **Filesystem Check Speed**: `is_course_downloaded()` SHALL complete within 10ms for local storage
- **Batch Checking**: Checking 100 courses SHALL complete within 500ms
- **Caching**: Filesystem state checks SHALL be cached for 1 second to reduce repeated I/O
- **Scalability**: Performance SHALL not degrade with thousands of courses
- **Network Storage**: SHALL handle network drives gracefully (timeout after 100ms)

**Priority**: P0 (Critical)

---

### NFR-2: Code Architecture and Modularity

- **Single Responsibility**:
  - `download_state.rs`: Filesystem-based state detection helpers
  - `db.rs`: Remove all `downloaded` field updates (keep metadata only)
  - Tauri commands: Return computed `downloaded` status with course data

- **Modular Design**:
  - State detection logic SHALL be centralized in dedicated module
  - All components SHALL use shared helper functions
  - No direct filesystem checks scattered in business logic

- **Clear Interfaces**:
  - `is_course_downloaded(storage_path, course_slug) -> bool`
  - `is_video_downloaded(file_path) -> bool`
  - `get_download_state(course_path) -> DownloadState`
  - Backend SHALL compute and include `downloaded` in API responses

- **No Breaking Changes**:
  - Database schema SHALL remain compatible (fields deprecated, not removed)
  - Frontend API SHALL remain compatible (still receives `downloaded` field)

**Priority**: P0 (Critical)

---

### NFR-3: Reliability

- **Always Accurate**: Download state SHALL always reflect filesystem reality
- **Self-Healing**: System SHALL auto-detect manual file changes without user intervention
- **Crash Recovery**: Partial downloads SHALL be detectable and resumable
- **No Stale State**: Database cannot contain stale `downloaded` flags (ignored entirely)
- **Idempotent**: Multiple state checks SHALL always return same result for same filesystem state

**Priority**: P0 (Critical)

---

### NFR-4: Backward Compatibility

- **Database Schema**: Existing `downloaded` fields SHALL remain in schema (not dropped)
- **API Compatibility**: Frontend SHALL still receive `downloaded` field (computed, not from DB)
- **Rollback Support**: Downgrading to previous version SHALL work (old fields still exist)
- **Migration Safety**: Upgrading SHALL not require database reset or data loss
- **Existing Downloads**: All previously downloaded courses SHALL be detected correctly

**Priority**: P0 (Critical)

---

### NFR-5: Usability

- **Transparent**: Users SHALL see accurate download state without manual refresh
- **Fast Feedback**: Download state updates SHALL reflect immediately after filesystem changes
- **Clear Indicators**: UI SHALL clearly show "Downloaded", "Partial", or "Not Downloaded"
- **Error Messages**: Filesystem errors SHALL show user-friendly messages
- **No User Action**: State synchronization SHALL happen automatically

**Priority**: P1 (High)

---

## Technical Constraints

1. **Filesystem Access**: Requires read permissions to storage directory
2. **Performance**: Must efficiently check hundreds of courses without blocking UI
3. **Cross-Platform**: Must work on Windows, macOS, and Linux file systems
4. **Concurrency**: Must be thread-safe for concurrent state checks
5. **Database Schema**: Cannot drop existing fields (backward compatibility)

## Dependencies

### External Dependencies
- **Filesystem**: Reliable access to local or network storage
- **Rust std::fs**: For file existence and metadata checks

### Internal Dependencies
- **Existing `db.rs`**: Keep `download_path` field for location metadata
- **Existing download logic**: Remove `downloaded` field updates
- **Frontend components**: Update to use computed `downloaded` status
- **Tauri commands**: Modify to compute state before returning data

## Out of Scope (For This Iteration)

1. **Smart Validation**: Deep content validation (checksums, file integrity)
2. **Download Health Score**: Metrics on download completeness quality
3. **Automatic Repair**: Auto-fix partial or corrupted downloads
4. **Storage Quotas**: Track total storage usage dynamically
5. **File Deduplication**: Detect duplicate course files
6. **Cloud Storage**: Special handling for cloud-synced folders
7. **Performance Monitoring**: Detailed metrics on state check performance

## Success Metrics

1. **State Accuracy**: 100% accuracy between filesystem and displayed state
2. **No Desync Bugs**: Zero reported bugs related to state synchronization
3. **Performance**: State checks complete within 10ms for 95% of operations
4. **Self-Healing**: Manual file changes detected within 1 second of UI refresh
5. **Code Simplification**: 30% reduction in state management code

## Future Enhancements

1. **Smart Caching**: Cache state for longer periods with filesystem watchers for invalidation
2. **Background Validation**: Periodically verify downloaded files for corruption
3. **Storage Analytics**: Dashboard showing total downloaded size and trends
4. **Automatic Cleanup**: Detect and offer to remove orphaned files
5. **Cloud Integration**: Handle cloud-synced storage folders specially
6. **Download Health**: Score each download for completeness and validity
7. **Filesystem Watchers**: React to external file changes in real-time

## Assumptions

1. Storage path is accessible and has read permissions
2. Course directory structure follows convention: `{storage_path}/courses/{course_slug}/`
3. Video files follow convention: `{course_path}/videos/{video_filename}.mp4`
4. Users accept slight performance overhead from filesystem checks (negligible)
5. Existing `download_path` fields in database are accurate
6. Filesystem operations are fast enough for synchronous checking (local storage)
