# Requirements: Video Courses Filter

## Introduction

This feature adds a filter to the MIT OCW Offline course browser that allows users to display only courses that contain video lectures. Currently, users can filter by level, department, search terms, and downloaded status, but there is no way to identify or filter courses based on video availability before downloading.

This feature will:
1. **Detect video availability** for each course in the catalog
2. **Add a filter checkbox** to show only courses with videos
3. **Display video indicators** on course cards to show which courses have videos
4. **Cache video availability** to avoid repeated detection calls

**Value Proposition**: Users can quickly discover MIT courses with video lectures, which are often the most valuable learning resources, and focus their downloads on video-rich courses suitable for offline learning.

## Alignment with Product Vision

From `product.md`:

> **Core Features - Course Browser**: "Browse complete MIT OCW catalog, Search courses by title, department, or keywords, Filter by department and course level"

> **Problem Statement**: "Need to access course materials during commutes or travel"

Video lectures are critical content for learners who want comprehensive offline learning experiences. This filter helps users:

- **Discover Content** - Quickly identify courses with rich video content
- **Make Informed Decisions** - Choose which courses to download based on video availability
- **Save Bandwidth** - Prioritize downloading video courses when on good internet connections
- **User Experience** - Streamline the course discovery process with clear video indicators

## Problem Statement

### Current Limitations

1. **Hidden Video Information**: Users cannot tell which courses have videos until they download them or visit the MIT OCW website
2. **Inefficient Discovery**: Users must manually check each course's website to verify video availability
3. **Poor Planning**: Users cannot plan video downloads based on bandwidth availability
4. **Suboptimal Filtering**: Existing filters (level, department, downloaded) don't address the critical question: "Which courses have video lectures?"
5. **Wasted Time**: Users may download courses expecting videos, only to find text-based materials

### Target User Scenarios

**Scenario 1: Bandwidth-Constrained Student**
- Has limited WiFi access at library (2 hours per week)
- Wants to maximize value by downloading video courses during WiFi time
- **Current**: Must guess which courses have videos or check MIT website manually
- **Desired**: Filter to "Courses with videos" and download those first

**Scenario 2: Visual Learner**
- Learns best from video lectures rather than reading
- Browsing catalog of 300+ courses
- **Current**: No way to identify video-based courses in the browser
- **Desired**: See video badge/indicator on each course card and filter by videos

**Scenario 3: Commuter Planning Downloads**
- Taking overnight train tomorrow, wants to download video lectures tonight
- Has 10GB bandwidth limit this month
- **Current**: Downloads random courses, some have no videos
- **Desired**: Filter to video courses only, see estimated video count before download

**Scenario 4: Course Comparison**
- Comparing MIT 6.006 vs 6.046 (Algorithm courses)
- Wants to know which has more comprehensive video content
- **Current**: Must visit both course websites separately
- **Desired**: See video count displayed on course cards in browser

## Requirements

### REQ-1: Video Availability Detection

**User Story**: As a system, I need to detect whether each course has video lectures, so that I can display this information to users in the course browser.

#### Acceptance Criteria (EARS Format)

1. WHEN course list is loaded THEN system SHALL check for video availability for each course
2. WHEN checking video availability THEN system SHALL use existing `detect_course_videos` command
3. IF course has at least one video THEN system SHALL mark course as `has_videos: true`
4. IF course has zero videos THEN system SHALL mark course as `has_videos: false`
5. WHEN video detection completes THEN system SHALL store result in database to avoid re-checking
6. IF video detection fails for a course THEN system SHALL mark `has_videos` as NULL/unknown and continue with other courses

**Priority**: P0 (Critical)

---

### REQ-2: Database Schema Enhancement

**User Story**: As a system, I need to store video availability information in the database, so that I can filter courses efficiently without repeated API calls.

#### Acceptance Criteria

1. WHEN database schema is updated THEN courses table SHALL include new column `has_videos BOOLEAN NULL`
2. WHEN course is synced from MIT OCW THEN `has_videos` SHALL default to NULL (unknown)
3. WHEN video detection runs for a course THEN `has_videos` SHALL be updated to TRUE or FALSE
4. WHEN loading courses for browser THEN system SHALL include `has_videos` field in Course type
5. IF `has_videos` is NULL THEN system SHALL treat it as unknown (not filtered out by either setting)
6. WHEN course data is re-synced THEN `has_videos` field SHALL be preserved unless video structure changed

**Priority**: P0 (Critical)

---

### REQ-3: Course Browser Filter UI

**User Story**: As a user browsing courses, I want a checkbox to filter only courses with videos, so that I can quickly find video-rich courses.

#### Acceptance Criteria

1. WHEN viewing course browser THEN system SHALL display checkbox labeled "Show only courses with videos"
2. WHEN checkbox is unchecked (default) THEN system SHALL display all courses regardless of video availability
3. WHEN checkbox is checked THEN system SHALL display only courses where `has_videos = TRUE`
4. IF no courses match filter criteria THEN system SHALL display message "No courses with videos found matching your filters"
5. WHEN "Show only courses with videos" is checked AND "Show only downloaded" is checked THEN system SHALL show courses matching BOTH criteria
6. WHEN filter changes THEN course list SHALL update immediately without page reload

**Priority**: P0 (Critical)

---

### REQ-4: Video Indicator on Course Cards

**User Story**: As a user browsing courses, I want to see which courses have videos without applying filters, so that I can make informed download decisions.

#### Acceptance Criteria

1. WHEN course card is displayed AND `has_videos = TRUE` THEN system SHALL show video badge/icon
2. WHEN course has videos THEN badge SHALL display "📹 Has Videos" or video count if known
3. IF video count is available THEN badge SHALL display "📹 {count} videos" (e.g., "📹 24 videos")
4. WHEN course has no videos (`has_videos = FALSE`) THEN system SHALL NOT display video badge
5. IF `has_videos` is NULL (unknown) THEN system SHALL display "📹 Video status unknown" in muted/gray style
6. WHEN user hovers over video badge THEN system SHALL show tooltip with video details

**Priority**: P1 (High)

---

### REQ-5: Background Video Detection

**User Story**: As a user who just synced courses, I want the system to automatically detect video availability in the background, so that video filter information is available without manual intervention.

#### Acceptance Criteria

1. WHEN course sync completes THEN system SHALL offer option to "Detect videos for all courses"
2. IF user confirms THEN system SHALL queue background job to check video availability for all courses
3. WHEN background detection runs THEN system SHALL process courses in batches (10 at a time) to avoid overwhelming server
4. WHEN processing each course THEN system SHALL add 500ms delay between requests (rate limiting)
5. WHEN detection is in progress THEN system SHALL display progress indicator: "Detecting videos... ({completed}/{total})"
6. IF user navigates away THEN background detection SHALL continue running
7. WHEN detection completes THEN system SHALL refresh course list to show updated video indicators
8. IF detection is interrupted THEN system SHALL resume from last processed course on next run

**Priority**: P1 (High)

---

### REQ-6: Filter State Persistence

**User Story**: As a user who frequently filters by videos, I want my filter preference to be remembered, so that I don't have to re-apply it every session.

#### Acceptance Criteria

1. WHEN user checks "Show only courses with videos" THEN system SHALL save preference to local storage
2. WHEN user reopens application THEN system SHALL restore previous filter state
3. IF user clears filters THEN system SHALL update saved preference
4. WHEN filter state is saved THEN system SHALL save ALL filter states (level, department, search, downloaded, videos)
5. IF local storage is unavailable THEN system SHALL use in-memory state only (no persistence)

**Priority**: P2 (Medium)

---

### REQ-7: Video Detection On-Demand

**User Story**: As a user viewing a specific course, I want to manually trigger video detection for that course, so that I can get up-to-date video information without waiting for background processing.

#### Acceptance Criteria

1. WHEN viewing course card AND `has_videos` is NULL THEN system SHALL show "Check for videos" button
2. WHEN user clicks "Check for videos" THEN system SHALL call `detect_course_videos` for that course
3. WHEN detection is in progress THEN button SHALL show loading state "Checking..."
4. WHEN detection completes THEN system SHALL update course card with video badge or "No videos" message
5. IF detection fails THEN system SHALL display error: "Could not detect videos. Try again later."
6. WHEN video detection succeeds THEN system SHALL update database `has_videos` field

**Priority**: P2 (Medium)

---

## Non-Functional Requirements

### NFR-1: Performance

- **Video Detection**: SHALL complete within 3 seconds per course for detection
- **Filter Update**: Applying filter SHALL update UI within 100ms (client-side filtering)
- **Background Processing**: SHALL detect videos for 100 courses in under 2 minutes (with rate limiting)
- **Database Query**: Loading courses with video filter SHALL complete within 200ms for 1000+ courses
- **Memory Efficiency**: Storing video availability SHALL add < 1 byte per course (boolean field)

**Priority**: P0 (Critical)

---

### NFR-2: Code Architecture and Modularity

- **Single Responsibility**:
  - Extend `Course` type with `has_videos` field
  - Add filter logic to `CourseBrowser` component
  - Create utility function `detectVideoAvailability()` for background processing
  - Extend `db.rs` with video availability queries

- **Modular Design**:
  - Video filter SHALL be independent of other filters
  - Existing filter logic SHALL work unchanged
  - Video detection SHALL be optional background process

- **Dependency Management**:
  - Reuse existing `detect_course_videos` Tauri command
  - Leverage existing filter state management in `CourseBrowser`

- **Clear Interfaces**:
  - Frontend: Add `has_videos` to Course TypeScript interface
  - Backend: Add `has_videos` column to courses table
  - Tauri command: Optional new command `detect_all_videos` or use existing `detect_course_videos` in loop

**Priority**: P0 (Critical)

---

### NFR-3: Usability

- **Clear Labeling**: Filter checkbox SHALL use clear language: "Show only courses with videos"
- **Visual Indicators**: Video badge SHALL be visually distinct (icon + text)
- **Progressive Enhancement**: Feature SHALL work gracefully even if some courses have unknown video status
- **No Blocking**: Video detection SHALL NOT block user from browsing/filtering courses
- **Feedback**: Background detection SHALL show progress to user

**Priority**: P1 (High)

---

### NFR-4: Reliability

- **Graceful Degradation**: IF video detection fails for some courses, other courses SHALL still display correctly
- **Data Integrity**: Video availability data SHALL be cached but refreshable
- **Error Handling**: Network failures during detection SHALL NOT crash application
- **State Consistency**: Filter state SHALL remain consistent across page updates

**Priority**: P1 (High)

---

### NFR-5: Compatibility

- **Database Migration**: SHALL provide migration script to add `has_videos` column to existing databases
- **Backward Compatibility**: Existing courses without video data SHALL display correctly (NULL state)
- **Cross-Platform**: Filter UI SHALL work consistently on Windows, macOS, and Linux

**Priority**: P1 (High)

---

## Technical Constraints

1. **Existing Video Detection**: Must use existing `detect_course_videos` command (from course-video-download spec)
2. **Database Schema**: Must extend existing `courses` table with new column
3. **Rate Limiting**: Must respect MIT OCW servers (500ms delay between detection requests)
4. **Frontend State**: Must integrate with existing filter state in `CourseBrowser` component
5. **Course Type**: Must extend Course TypeScript interface and Rust Course struct

## Out of Scope (For This Iteration)

1. **Video Quality Filter**: Filtering by video resolution/quality
2. **Video Duration Filter**: Filtering by total lecture hours
3. **Subtitle Availability**: Filtering by caption/subtitle availability
4. **Batch Video Download**: Downloading videos for all filtered courses at once
5. **Video Type Filter**: Distinguishing between lecture videos, recitations, tutorials
6. **Advanced Video Metadata**: Filtering by video upload date, format, etc.

## Success Metrics

1. **Adoption**: 40% of users apply video filter within first month
2. **Accuracy**: Video detection achieves >95% accuracy for courses with videos
3. **Performance**: Background video detection completes for 300 courses in < 3 minutes
4. **User Satisfaction**: Users report easier discovery of video courses in feedback
5. **Download Patterns**: Increase in downloads of video-rich courses after filter implementation

## Dependencies

### External Dependencies
- **MIT OCW Infrastructure**: Video gallery pages must remain accessible
- **Existing Video Detection**: Relies on `detect_course_videos` Tauri command from course-video-download spec

### Internal Dependencies
- **Course Database**: Requires modification to `courses` table schema
- **CourseBrowser Component**: Requires updates to filter UI and logic
- **Course Type**: Requires updates to TypeScript `Course` interface and Rust `Course` struct
- **Database Migrations**: May need migration system for adding `has_videos` column

## Future Enhancements

1. **Smart Detection**: Auto-detect videos when course is viewed (lazy loading)
2. **Video Count Display**: Show exact number of videos per course
3. **Total Duration**: Display total hours of video content per course
4. **Advanced Filters**: Combine with "10+ videos", "Has subtitles", etc.
5. **Video Preview**: Show first video thumbnail on course card
6. **Bulk Operations**: "Download all filtered courses with videos" button
7. **Sorting by Videos**: Sort courses by number of videos (descending)
8. **Video Quality Badges**: Indicate HD vs SD video availability
9. **Last Updated**: Show when video content was last updated
10. **Recommended Video Courses**: Highlight popular video courses based on download stats

## Assumptions

1. Video detection using `detect_course_videos` is reliable and performant enough for batch operations
2. Course sync frequency is low enough that video availability doesn't change often (caching is valid)
3. Users understand "has videos" means "has YouTube lecture videos" not just embedded clips
4. SQLite database can handle additional `has_videos` column efficiently with proper indexing
5. MIT OCW video gallery structure remains stable (as assumed in course-video-download spec)
