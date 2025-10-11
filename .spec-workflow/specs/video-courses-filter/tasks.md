# Tasks Document: Video Courses Filter

## Task List

- [ ] 1. Add database migration for has_videos column
  - File: `apps/ocw-offline/src-tauri/src/db.rs`
  - Add `migrate_db_v4()` function to add `has_videos` column and index
  - Call migration in `init_db()` function
  - Purpose: Extend database schema to store video availability per course
  - _Leverage: `migrate_db_v2()` and `migrate_db_v3()` patterns in db.rs_
  - _Requirements: REQ-2 (Database Schema Enhancement)_
  - _Prompt: Implement the task for spec video-courses-filter, first run spec-workflow-guide to get the workflow guide then implement the task: Role: Rust Backend Developer specializing in SQLite and database migrations | Task: Add migrate_db_v4() function following REQ-2 to add has_videos BOOLEAN NULL column to courses table and create index idx_courses_has_videos, then integrate migration into init_db() function. Use .ok() pattern from migrate_db_v2/v3 for idempotency. | Restrictions: Must follow existing migration patterns, do not modify existing migrations, ensure column addition is idempotent with .ok(), must create index for query performance | Success: Migration function compiles, has_videos column and index created successfully, init_db() calls migrate_db_v4() after migrate_db_v3(), existing data preserved with NULL values. Mark task in_progress in tasks.md at start, mark completed when done._

- [ ] 2. Update Rust Course struct with has_videos field
  - File: `apps/ocw-offline/src-tauri/src/db.rs`
  - Add `has_videos: Option<bool>` field to Course struct
  - Ensure sqlx FromRow derives correctly
  - Purpose: Support new database column in Rust type system
  - _Leverage: Existing Course struct definition in db.rs_
  - _Requirements: REQ-2 (Database Schema Enhancement)_
  - _Prompt: Implement the task for spec video-courses-filter, first run spec-workflow-guide to get the workflow guide then implement the task: Role: Rust Developer with expertise in serde and sqlx derives | Task: Add has_videos: Option<bool> field to Course struct following REQ-2, ensuring proper serde Serialize/Deserialize and sqlx FromRow compatibility. | Restrictions: Must maintain existing field order for compatibility, do not break existing serialization, ensure Option<bool> correctly maps to NULLABLE BOOLEAN in SQLite | Success: Course struct compiles with new field, sqlx queries work correctly, serde serialization/deserialization works, Option<bool> correctly represents NULL/TRUE/FALSE states. Mark task in_progress in tasks.md at start, mark completed when done._

- [ ] 3. Add database function to update has_videos status
  - File: `apps/ocw-offline/src-tauri/src/db.rs`
  - Implement `update_course_has_videos(pool, course_id, has_videos)` function
  - Add UPDATE query with updated_at timestamp
  - Purpose: Provide database function to update video availability status
  - _Leverage: `mark_course_downloaded()` and `update_sync_metadata()` patterns in db.rs_
  - _Requirements: REQ-2 (Database Schema Enhancement)_
  - _Prompt: Implement the task for spec video-courses-filter, first run spec-workflow-guide to get the workflow guide then implement the task: Role: Rust Backend Developer with sqlx expertise | Task: Create update_course_has_videos() async function following REQ-2, accepting SqlitePool, course_id: i64, and has_videos: bool parameters. Use UPDATE query with bound parameters and set updated_at to CURRENT_TIMESTAMP. Follow error handling pattern from existing update functions. | Restrictions: Must use parameterized queries (sqlx bind), must update updated_at timestamp, follow existing function signatures and Result<()> return type | Success: Function compiles and executes UPDATE correctly, has_videos and updated_at fields updated in database, proper error handling with anyhow::Result. Mark task in_progress in tasks.md at start, mark completed when done._

- [ ] 4. Add Tauri command for updating video status
  - File: `apps/ocw-offline/src-tauri/src/lib.rs`
  - Create `update_course_has_videos` Tauri command
  - Add to invoke_handler in run() function
  - Purpose: Expose video status update to frontend via IPC
  - _Leverage: Existing Tauri commands like `save_courses` and `update_sync_metadata` patterns in lib.rs_
  - _Requirements: REQ-2 (Database Schema Enhancement)_
  - _Prompt: Implement the task for spec video-courses-filter, first run spec-workflow-guide to get the workflow guide then implement the task: Role: Rust/Tauri Developer with IPC expertise | Task: Create update_course_has_videos Tauri command following REQ-2, accepting State<AppState>, course_id: i64, and has_videos: bool. Call db::update_course_has_videos() with proper error handling using .map_err(|e| e.to_string()). Add command to invoke_handler macro in run() function. | Restrictions: Must follow existing command patterns with Result<String, String>, must lock db_pool and check if initialized, use .map_err(|e| e.to_string()) for error conversion | Success: Command compiles and registers correctly, can be invoked from frontend, updates database successfully, returns appropriate success message. Mark task in_progress in tasks.md at start, mark completed when done._

- [ ] 5. Update TypeScript Course interface with has_videos field
  - File: `apps/ocw-offline/src/types/Course.ts`
  - Add `has_videos?: boolean | null` field to Course interface
  - Purpose: Support video availability in frontend type system
  - _Leverage: Existing Course interface definition_
  - _Requirements: REQ-2 (Database Schema Enhancement), REQ-3 (Course Browser Filter UI)_
  - _Prompt: Implement the task for spec video-courses-filter, first run spec-workflow-guide to get the workflow guide then implement the task: Role: TypeScript Developer specializing in type systems | Task: Add has_videos?: boolean | null field to Course interface following REQ-2 and REQ-3. Use optional field (?) for backward compatibility. | Restrictions: Must not break existing Course interface usage, field must be optional, support null/undefined/true/false states | Success: Interface compiles without errors, no TypeScript errors in components using Course type, properly represents tri-state (unknown/has/no videos). Mark task in_progress in tasks.md at start, mark completed when done._

- [ ] 6. Add video filter to CourseBrowser filter state
  - File: `apps/ocw-offline/src/components/CourseBrowser.tsx`
  - Add `showOnlyVideos: false` to filter state initialization
  - Update filteredCourses logic to include video filter check
  - Purpose: Enable filtering courses by video availability
  - _Leverage: Existing filter state pattern and filteredCourses logic in CourseBrowser.tsx_
  - _Requirements: REQ-3 (Course Browser Filter UI)_
  - _Prompt: Implement the task for spec video-courses-filter, first run spec-workflow-guide to get the workflow guide then implement the task: Role: React Developer with TypeScript and state management expertise | Task: Add showOnlyVideos: false to filter useState initialization following REQ-3. Update filteredCourses filter function to add: const matchesVideos = !filter.showOnlyVideos || course.has_videos === true. Include matchesVideos in return statement with other match conditions using &&. | Restrictions: Must follow existing filter pattern, do not modify other filter logic, only filter courses with has_videos === true (exclude null and false) | Success: Filter state includes showOnlyVideos field, filtering logic works correctly for all three states (null/true/false), no TypeScript errors. Mark task in_progress in tasks.md at start, mark completed when done._

- [ ] 7. Add video filter checkbox UI to CourseBrowser
  - File: `apps/ocw-offline/src/components/CourseBrowser.tsx`
  - Add checkbox for "Show only courses with videos" filter
  - Place after "Show only downloaded" checkbox
  - Purpose: Provide UI control for video filter
  - _Leverage: Existing "Show only downloaded" checkbox pattern in CourseBrowser.tsx_
  - _Requirements: REQ-3 (Course Browser Filter UI)_
  - _Prompt: Implement the task for spec video-courses-filter, first run spec-workflow-guide to get the workflow guide then implement the task: Role: React/Frontend Developer with UI component expertise | Task: Add video filter checkbox following REQ-3, copying pattern from "Show only downloaded" checkbox. Use same className structure (action-buttons-row), label text "Show only courses with videos", bind to filter.showOnlyVideos state. Place after showOnlyDownloaded checkbox in search-filters-row div. | Restrictions: Must match existing checkbox styling and structure, use existing className patterns, maintain consistent spacing with other filters | Success: Checkbox renders correctly, toggles filter.showOnlyVideos state, visually consistent with other filters, accessible. Mark task in_progress in tasks.md at start, mark completed when done._

- [ ] 8. Add video badges to course cards
  - File: `apps/ocw-offline/src/components/CourseBrowser.tsx`
  - Add conditional video badge rendering based on has_videos value
  - Show different badges for true/false/null states
  - Purpose: Display video availability status on each course card
  - _Leverage: Existing course card structure and conditional rendering patterns in CourseBrowser.tsx_
  - _Requirements: REQ-4 (Video Indicator on Course Cards)_
  - _Prompt: Implement the task for spec video-courses-filter, first run spec-workflow-guide to get the workflow guide then implement the task: Role: React Developer with conditional rendering expertise | Task: Add video badge rendering following REQ-4 in course card rendering section. Add three conditional blocks: {course.has_videos === true && (show "📹 Has Videos" badge)}, {course.has_videos === false && (show "No videos" with opacity: 0.6)}, {course.has_videos === null/undefined && (show "Video status unknown" with opacity: 0.4)}. Use course-card-info-row and course-card-label classes. | Restrictions: Must use existing CSS classes, place badges in appropriate position within course card, handle all three states (null/true/false), maintain visual hierarchy | Success: Badges display correctly for all three states, styling is consistent with course card design, conditionals work properly. Mark task in_progress in tasks.md at start, mark completed when done._

- [ ] 9. Add background video detection function (optional enhancement)
  - File: `apps/ocw-offline/src/components/CourseBrowser.tsx`
  - Create `detectVideosForAllCourses` async function
  - Add button to trigger detection
  - Purpose: Allow users to detect videos for all courses in batch
  - _Leverage: Existing invoke patterns, detect_course_videos command, and async operations in CourseBrowser.tsx_
  - _Requirements: REQ-5 (Background Video Detection)_
  - _Prompt: Implement the task for spec video-courses-filter, first run spec-workflow-guide to get the workflow guide then implement the task: Role: React Developer with async/await and API integration expertise | Task: Create detectVideosForAllCourses async function following REQ-5. Filter courses where has_videos is null/undefined. Loop through courses, invoke detect_course_videos with courseUrl and courseId, then invoke update_course_has_videos with result. Add 500ms delay between requests using setTimeout wrapped in Promise. Add try/catch for error handling. Create button near refresh button with onClick handler and disabled={loading} prop. Call loadCachedCourses() after completion. | Restrictions: Must implement rate limiting (500ms), must handle errors gracefully without stopping batch, must reload courses after completion, button must disable during loading | Success: Function processes all courses with unknown video status, rate limiting works (500ms between requests), errors logged but don't stop batch, courses reload with updated badges, button works correctly. Mark task in_progress in tasks.md at start, mark completed when done._

- [ ] 10. Add unit tests for database functions
  - File: `apps/ocw-offline/src-tauri/src/db.rs` (in tests module)
  - Write tests for `update_course_has_videos` function
  - Test migration v4 idempotency
  - Purpose: Ensure database functions work correctly
  - _Leverage: Existing test patterns in db.rs tests module_
  - _Requirements: REQ-2 (Database Schema Enhancement)_
  - _Prompt: Implement the task for spec video-courses-filter, first run spec-workflow-guide to get the workflow guide then implement the task: Role: Rust Test Engineer with tokio and sqlx testing expertise | Task: Add test_update_course_has_videos and test_migrate_db_v4_idempotency tests following REQ-2. Use setup_test_db() pattern from existing tests. Test: 1) insert course, 2) update has_videos to true, 3) query and assert has_videos = Some(true), 4) update to false and verify. Test migration idempotency by calling migrate_db_v4 twice. | Restrictions: Must use #[tokio::test] attribute, must use existing test helper functions, tests must be independent and cleanup after themselves | Success: Tests pass consistently, update_course_has_videos works for both true and false, migration is idempotent, tests use proper assertions. Mark task in_progress in tasks.md at start, mark completed when done._

- [ ] 11. Add integration test for video filter flow
  - File: `apps/ocw-offline/src-tauri/src/lib.rs` (in tests module)
  - Test end-to-end flow: insert courses, detect videos, update status, query filtered
  - Purpose: Verify complete video filter workflow
  - _Leverage: Existing integration test patterns in lib.rs tests module_
  - _Requirements: REQ-3 (Course Browser Filter UI), REQ-5 (Background Video Detection)_
  - _Prompt: Implement the task for spec video-courses-filter, first run spec-workflow-guide to get the workflow guide then implement the task: Role: Integration Test Engineer with system testing expertise | Task: Create test_video_filter_workflow integration test following REQ-3 and REQ-5. Test flow: 1) setup test db and insert 3 courses, 2) update course 1 has_videos=true and course 2 has_videos=false (leave course 3 null), 3) query all courses, 4) filter where has_videos=true, 5) assert only 1 course returned. Use existing test helper functions. | Restrictions: Must test realistic workflow, must use existing test patterns, test must be self-contained with setup and teardown | Success: Integration test passes, verifies complete workflow from insert to filtered query, properly tests all three states of has_videos field. Mark task in_progress in tasks.md at start, mark completed when done._

- [ ] 12. Update documentation and add inline comments
  - Files: Multiple files modified in previous tasks
  - Add doc comments to new functions explaining purpose and parameters
  - Add inline comments for complex logic
  - Purpose: Ensure code maintainability and clarity
  - _Leverage: Existing documentation patterns in codebase_
  - _Requirements: NFR-2 (Code Architecture and Modularity)_
  - _Prompt: Implement the task for spec video-courses-filter, first run spec-workflow-guide to get the workflow guide then implement the task: Role: Technical Writer and Senior Developer | Task: Add comprehensive documentation following NFR-2. Add Rust doc comments (///) to migrate_db_v4(), update_course_has_videos(), and update_course_has_videos command explaining purpose, parameters, returns, and examples. Add JSDoc comments to TypeScript Course interface and detectVideosForAllCourses function. Add inline comments explaining video filter logic and tri-state handling. | Restrictions: Must follow existing documentation style, use proper doc comment syntax for each language (/// for Rust, /** */ for TypeScript), keep comments concise and meaningful | Success: All new functions have clear documentation, complex logic is explained with inline comments, documentation follows project conventions. Mark task in_progress in tasks.md at start, mark completed when done._

## Implementation Notes

### Task Dependencies

Tasks should be completed in order for optimal workflow:

1. **Database Layer (Tasks 1-3)**: Complete first as foundation
   - Task 1 → Task 2 → Task 3

2. **Backend API (Task 4)**: Depends on database layer
   - Tasks 1-3 → Task 4

3. **Frontend Types (Task 5)**: Can be done in parallel with Task 4
   - Task 2 → Task 5

4. **Frontend UI (Tasks 6-8)**: Depends on types and backend
   - Tasks 4-5 → Task 6 → Task 7 → Task 8

5. **Optional Enhancement (Task 9)**: Depends on all core tasks
   - Tasks 1-8 → Task 9

6. **Testing (Tasks 10-11)**: Can be done alongside implementation
   - Task 3 → Task 10
   - Tasks 8-9 → Task 11

7. **Documentation (Task 12)**: Final task after all implementations
   - Tasks 1-11 → Task 12

### Key Integration Points

- **Database Migration**: Must run on app startup via `init_db()`
- **Tauri Commands**: Must be registered in `invoke_handler!` macro
- **Filter Logic**: Integrates with existing level/department/search/downloaded filters
- **Video Detection**: Reuses existing `detect_course_videos` command from course-video-download spec

### Testing Strategy

- **Unit Tests (Task 10)**: Test database functions in isolation
- **Integration Tests (Task 11)**: Test complete workflow from database to UI
- **Manual Testing**: Test UI interactions, filter combinations, and video badge display

### Rollback Plan

If issues arise:
1. Migration v4 is idempotent and can be safely re-run
2. has_videos column being NULL is safe (represents unknown state)
3. Frontend gracefully handles missing has_videos field (optional TypeScript field)
4. Feature can be disabled by not using the filter checkbox

## Success Criteria

All tasks completed when:
- ✅ Database migration adds has_videos column and index
- ✅ Rust Course struct includes has_videos field
- ✅ Database function updates has_videos status
- ✅ Tauri command exposes update functionality
- ✅ TypeScript Course interface includes has_videos
- ✅ Filter UI checkbox controls video filtering
- ✅ Course cards display video badges
- ✅ Background detection function works (optional)
- ✅ Unit tests pass for database functions
- ✅ Integration tests pass for complete workflow
- ✅ Code is documented with clear comments
- ✅ No regressions in existing course browser functionality
