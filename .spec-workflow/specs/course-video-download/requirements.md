# Requirements: Course Video Download

## Introduction

This feature extends the MIT OCW Offline application to automatically download YouTube lecture videos alongside course materials. Currently, when users download a course, they receive only the course package (ZIP file) containing PDFs, assignments, and other static materials. Videos are excluded due to file size and must be accessed online. This creates a significant gap in the "offline learning" experience.

This feature will:
1. **Detect video content** in MIT OCW courses during download
2. **Extract YouTube video URLs** from course video gallery pages
3. **Download videos locally** using industry-standard tools (yt-dlp)
4. **Track download progress** with resume capability
5. **Store videos alongside** course materials for true offline access

**Value Proposition**: Users can access complete MIT courses—including video lectures—without internet connectivity, fulfilling the core promise of "MIT OCW Offline."

## Alignment with Product Vision

From `product.md`:

> **Problem Statement**: "Many learners face barriers: Unreliable or limited internet connectivity, high data costs in certain regions, need to access course materials during commutes or travel"

> **Solution**: "MIT OCW Offline provides... **Downloading** - Save complete courses for offline access"

Currently, the "complete courses" promise is incomplete—videos remain online-only. This feature directly addresses:

- **Accessibility** - True offline access to all course content including lectures
- **Reliability** - No internet required for video playback after download
- **Cost Efficiency** - Download videos once on WiFi, watch unlimited times without data costs
- **User Experience** - Seamless single-click download of entire course (materials + videos)

## Problem Statement

### Current Limitations

1. **Incomplete Offline Experience**: Course downloads exclude video lectures, forcing users to remain online for the most valuable content
2. **Manual Video Downloads**: Users must visit YouTube separately, find course playlists, and download videos manually using third-party tools
3. **No Video Organization**: Even if downloaded manually, videos aren't integrated with course structure
4. **Discovery Gap**: Users may not realize a course has videos until after download
5. **Bandwidth Waste**: Streaming videos repeatedly consumes data; offline storage is more efficient

### Target User Scenarios

**Scenario 1: Student in Low-Bandwidth Region**
- Downloads MIT 6.006 (Introduction to Algorithms) on campus WiFi
- Wants to watch lecture videos at home where internet is slow/expensive
- **Current**: Must stream videos online, buffering constantly
- **Desired**: Videos downloaded locally, instant playback

**Scenario 2: Commuter Learner**
- Takes 2-hour train ride daily with no WiFi
- Downloaded course materials but can't access videos
- **Current**: Can only read PDFs, missing lecture explanations
- **Desired**: Watch downloaded lectures during commute

**Scenario 3: Archival User**
- Wants to preserve MIT courses for long-term reference
- Concerned about YouTube videos being removed/changed
- **Current**: Must use separate YouTube downloaders
- **Desired**: One-click archive of complete course including videos

## Requirements

### REQ-1: Video Detection and Discovery

**User Story**: As a user downloading a course, I want the system to automatically detect if the course has video lectures, so that I can download videos without manual discovery.

#### Acceptance Criteria (EARS Format)

1. WHEN user initiates course download THEN system SHALL check for video gallery pages at `/video_galleries/lecture-videos/` endpoint
2. IF video gallery page exists THEN system SHALL extract all video URLs from the page
3. WHEN videos are detected THEN system SHALL display count and total estimated size before download
4. IF no videos are found THEN system SHALL proceed with material-only download without errors
5. WHEN course has multiple video galleries (lectures, recitations, tutorials) THEN system SHALL detect and list all galleries

**Priority**: P0 (Critical)

---

### REQ-2: YouTube Video Extraction

**User Story**: As a system, I need to extract YouTube video IDs and metadata from MIT OCW video gallery pages, so that I can download the correct videos with proper naming.

#### Acceptance Criteria

1. WHEN video gallery page is loaded THEN system SHALL parse HTML to extract YouTube iframe src URLs
2. WHEN YouTube URL is found THEN system SHALL extract video ID using regex pattern `youtube\.com/embed/([a-zA-Z0-9_-]+)`
3. WHEN video is detected THEN system SHALL extract video title from page HTML
4. IF YouTube embed uses playlist format THEN system SHALL extract all video IDs from playlist
5. WHEN extraction completes THEN system SHALL validate all video IDs are valid YouTube format (11 characters, alphanumeric + underscore + hyphen)

**Priority**: P0 (Critical)

---

### REQ-3: Video Download with yt-dlp Integration

**User Story**: As a user, I want videos to be downloaded using reliable, industry-standard tools, so that downloads succeed and I get high-quality video files.

#### Acceptance Criteria

1. WHEN video download is initiated THEN system SHALL use `yt-dlp` tool (via Rust wrapper or CLI process)
2. WHEN downloading THEN system SHALL select best quality MP4 format available (max 1080p for storage efficiency)
3. IF yt-dlp is not installed THEN system SHALL display clear error message with installation instructions
4. WHEN download starts THEN system SHALL create video directory at `{storage_path}/courses/{course_slug}/videos/`
5. WHEN naming video files THEN system SHALL use format `{lecture_number}-{sanitized_title}.mp4`
6. IF video already exists and file size matches THEN system SHALL skip re-download
7. WHEN download fails THEN system SHALL retry up to 3 times with exponential backoff
8. IF all retries fail THEN system SHALL log error but continue with remaining videos

**Priority**: P0 (Critical)

**Technical Note**: Prefer `yt_dlp` Rust crate for async integration, fallback to CLI if needed.

---

### REQ-4: Download Progress Tracking

**User Story**: As a user downloading large video files, I want to see detailed progress information, so that I know the download is working and how long it will take.

#### Acceptance Criteria

1. WHEN video download starts THEN system SHALL display progress bar showing percentage complete
2. WHEN downloading THEN system SHALL show current video number and total (e.g., "Video 15/24")
3. WHEN downloading THEN system SHALL display download speed (MB/s) and ETA
4. WHEN video completes THEN system SHALL update database `course_content` table with `downloaded=true` and `file_path`
5. IF user cancels download THEN system SHALL store partial progress and allow resume later
6. WHEN all videos complete THEN system SHALL display summary: total videos downloaded, total size, total time

**Priority**: P1 (High)

---

### REQ-5: Database Integration and Tracking

**User Story**: As a system, I need to store video metadata in the database, so that the application can track which videos are downloaded and where they are stored.

#### Acceptance Criteria

1. WHEN video is detected THEN system SHALL insert record into `course_content` table with:
   - `course_id`: Foreign key to parent course
   - `content_type`: "video"
   - `title`: Video lecture title
   - `url`: YouTube watch URL
   - `file_path`: NULL (until downloaded)
   - `downloaded`: false
   - `size_bytes`: NULL (until downloaded)

2. WHEN video download completes THEN system SHALL update record with:
   - `file_path`: Local filesystem path
   - `downloaded`: true
   - `size_bytes`: Actual file size in bytes

3. WHEN user views course details THEN system SHALL query `course_content` table to show video status
4. IF video file is deleted manually THEN system SHALL detect missing file and update `downloaded` to false
5. WHEN course is deleted THEN system SHALL cascade delete all associated `course_content` video records

**Priority**: P0 (Critical)

---

### REQ-6: User Control and Configuration

**User Story**: As a user, I want control over video downloads, so that I can manage storage space and bandwidth according to my needs.

#### Acceptance Criteria

1. WHEN downloading course THEN system SHALL offer option: "Download with videos" or "Materials only"
2. WHEN "Download with videos" is selected THEN system SHALL show estimated total size before proceeding
3. IF user has settings panel THEN system SHALL provide global preference: "Always download videos", "Always skip videos", or "Ask each time"
4. WHEN downloading multiple courses THEN system SHALL provide option to download all videos in background queue
5. IF storage space is insufficient THEN system SHALL warn user before starting download
6. WHEN course has many videos (>20) THEN system SHALL offer option to download specific lectures only

**Priority**: P1 (High)

---

### REQ-7: Resume and Error Handling

**User Story**: As a user with unreliable internet, I want downloads to resume automatically after interruption, so that I don't lose progress or waste bandwidth.

#### Acceptance Criteria

1. IF internet connection drops mid-download THEN system SHALL pause and auto-resume when connection returns
2. WHEN application closes during download THEN system SHALL save progress to database
3. WHEN application reopens THEN system SHALL detect incomplete downloads and offer to resume
4. IF video file is corrupted or incomplete THEN system SHALL re-download from beginning
5. WHEN retry limit is reached THEN system SHALL mark video as "failed" but continue with other videos
6. WHEN download queue has failures THEN system SHALL display summary report with failed videos list

**Priority**: P1 (High)

---

### REQ-8: Video Playback Integration

**User Story**: As a user browsing downloaded courses, I want to play videos directly from the app, so that I have a seamless learning experience.

#### Acceptance Criteria

1. WHEN viewing course details page THEN system SHALL list all downloaded videos with play buttons
2. WHEN user clicks play button THEN system SHALL open video in system default video player
3. IF video is not downloaded THEN system SHALL show download button instead of play button
4. WHEN multiple videos exist THEN system SHALL display in lecture order
5. IF video file is missing THEN system SHALL show error message and option to re-download

**Priority**: P2 (Medium) - *Can be deferred to future iteration*

---

## Non-Functional Requirements

### NFR-1: Performance

- **Video Detection**: SHALL complete within 2 seconds per course
- **Download Speed**: SHALL utilize available bandwidth efficiently (not throttled below 1 MB/s on fast connections)
- **Database Operations**: Video metadata inserts/updates SHALL complete within 100ms
- **Concurrent Downloads**: SHALL support downloading videos from multiple courses simultaneously (max 3 concurrent)
- **Storage Efficiency**: SHALL use MP4 format with H.264 codec (widely compatible, efficient compression)

**Priority**: P0 (Critical)

---

### NFR-2: Code Architecture and Modularity

- **Single Responsibility**:
  - `video_scraper.rs`: Extract video URLs from MIT OCW pages
  - `video_downloader.rs`: Handle yt-dlp integration and download orchestration
  - `video_db.rs`: Database operations for video metadata (can extend existing `db.rs`)

- **Modular Design**:
  - Video download functionality SHALL be optional module
  - Existing course download flow SHALL work unchanged if video feature disabled

- **Dependency Management**:
  - Video download SHALL NOT block course material download
  - Failed video downloads SHALL NOT mark entire course download as failed

- **Clear Interfaces**:
  - Tauri commands: `detect_course_videos`, `download_course_videos`, `get_video_status`
  - Database functions: `insert_video`, `update_video_status`, `get_course_videos`

**Priority**: P0 (Critical)

---

### NFR-3: Security

- **Input Validation**: ALL YouTube URLs SHALL be validated against whitelist pattern before download
- **Path Traversal**: Video file paths SHALL be sanitized to prevent directory traversal attacks
- **Subprocess Safety**: yt-dlp SHALL be invoked with minimal permissions, no shell expansion
- **Content Verification**: Downloaded video files SHALL be verified (file size > 0, valid MP4 header)
- **No Credential Storage**: No YouTube API keys or credentials stored (yt-dlp handles auth if needed)

**Priority**: P0 (Critical)

---

### NFR-4: Reliability

- **Retry Logic**: Failed video downloads SHALL retry up to 3 times with exponential backoff (1s, 2s, 4s)
- **Atomic Database Updates**: Video metadata updates SHALL use transactions
- **Graceful Degradation**: IF yt-dlp fails to install, system SHALL continue functioning for non-video downloads
- **Error Recovery**: Corrupted partial downloads SHALL be detected and removed before retry
- **Crash Recovery**: IF application crashes during download, system SHALL resume on restart

**Priority**: P1 (High)

---

### NFR-5: Usability

- **Progress Transparency**: Users SHALL always see what video is downloading, progress %, and ETA
- **Clear Errors**: Error messages SHALL be user-friendly (e.g., "Video unavailable" not "HTTP 404")
- **Storage Awareness**: Users SHALL be warned before downloading if disk space < 2GB free
- **Cancel Anytime**: Users SHALL be able to cancel video downloads without affecting material downloads
- **Size Estimates**: Users SHALL see estimated video download size before confirming

**Priority**: P1 (High)

---

### NFR-6: Compatibility

- **Cross-Platform**: Video download SHALL work on Windows, macOS, and Linux
- **yt-dlp Installation**: System SHALL auto-detect yt-dlp or guide user to install
- **Video Format**: SHALL use MP4 (H.264) for maximum compatibility across devices
- **File Naming**: Video filenames SHALL be safe for all filesystems (no special characters)
- **Python Dependency**: yt-dlp requires Python 3.7+, system SHALL verify before using

**Priority**: P1 (High)

---

### NFR-7: Legal and Ethical

- **Attribution**: Downloaded videos SHALL retain MIT OCW attribution in metadata
- **Terms of Service**: Download behavior SHALL comply with YouTube Terms of Service
- **Rate Limiting**: SHALL respect MIT OCW servers with delays between requests (500ms minimum)
- **Fair Use**: Feature SHALL be clearly documented as "for educational purposes only"
- **No Redistribution**: Documentation SHALL warn users against redistributing downloaded content

**Priority**: P0 (Critical)

---

## Technical Constraints

1. **External Dependency**: Requires `yt-dlp` binary installed on user's system
2. **Python Runtime**: yt-dlp requires Python 3.7 or higher
3. **Storage Requirements**: Video lectures can be 100MB-500MB each, courses may have 20-40 lectures
4. **Network Dependency**: Initial download requires stable internet connection
5. **MIT OCW Structure**: Assumes current HTML structure of video gallery pages (may change)

## Out of Scope (For This Iteration)

1. **Subtitle/Caption Download**: Only video files, no SRT/VTT subtitle files
2. **Video Format Selection**: Fixed to MP4 (H.264), no user choice of codec/quality
3. **Bulk Course Video Download**: Download videos for multiple courses in one operation
4. **Video Streaming**: No in-app video streaming, only local playback
5. **Video Conversion**: No transcoding or format conversion
6. **Playlist Management**: No creation of playlists from course videos
7. **Interactive Video Features**: No annotations, chapters, or interactive elements
8. **Mobile App**: Feature scoped to desktop application only

## Success Metrics

1. **Adoption**: 60% of course downloads include video downloads within 3 months
2. **Completion Rate**: 90% of initiated video downloads complete successfully
3. **Performance**: Average video download speed ≥ 2 MB/s on broadband connections
4. **Reliability**: < 5% of video downloads fail after retries
5. **User Satisfaction**: Positive feedback on "complete offline experience"
6. **Storage Usage**: Average course with videos consumes < 5GB storage

## Dependencies

### External Dependencies
- **yt-dlp**: Command-line tool for downloading YouTube videos
- **Python**: Runtime for yt-dlp (version 3.7+)
- **FFmpeg**: May be required by yt-dlp for video processing
- **MIT OCW Infrastructure**: Continued availability of video gallery pages and YouTube embeds

### Internal Dependencies
- **Existing `downloader.rs`**: Can be extended or used as reference for progress tracking
- **Existing `scraper.rs`**: Pattern for HTML parsing with `scraper` crate
- **Existing `db.rs`**: `course_content` table already supports video tracking
- **Existing `lib.rs`**: Add new Tauri commands for video operations

## Future Enhancements

1. **Automatic Subtitle Download**: Download lecture transcripts/captions
2. **Video Quality Selection**: Let users choose resolution (720p vs 1080p)
3. **Incremental Updates**: Detect and download only new lectures added to course
4. **Video Search**: Full-text search across video transcripts
5. **Playback Progress Tracking**: Remember where user stopped watching
6. **In-App Video Player**: Embedded player instead of external app
7. **Batch Operations**: Download videos for all cached courses in one click
8. **Smart Downloads**: Only download videos for user's selected courses/topics
9. **Compression Options**: Offer lower-quality versions to save space
10. **Streaming Mode**: Stream from local storage to other devices on LAN

## Assumptions

1. MIT OCW will continue hosting videos on YouTube (current practice since 2008)
2. Video gallery page URL pattern (`/video_galleries/lecture-videos/`) remains stable
3. YouTube videos remain publicly accessible without authentication
4. Users have sufficient storage (20-50GB free for typical course collection)
5. Users will install yt-dlp when prompted (with clear instructions provided)
6. MIT's Terms of Use permit personal offline downloads for educational purposes
