# Requirements: Download Pause/Stop/Resume Control

## Introduction

This feature extends the MIT OCW Offline download functionality to provide users with manual control over download operations through pause, stop, and resume actions. Currently, when users initiate downloads (course materials and videos), they have limited control once the download begins. If users need to conserve bandwidth, prioritize other network activities, or respond to changing connectivity conditions, they must force-close the application or accept the download continuing.

This feature will:
1. **Enable pause/resume** for both course material and video downloads
2. **Provide stop/cancel** functionality to permanently halt unwanted downloads
3. **Persist download state** across application sessions for true resumability
4. **Display control UI** with intuitive pause/stop/resume buttons
5. **Manage download queues** efficiently when operations are paused or stopped

**Value Proposition**: Users gain full control over their download operations, enabling them to manage bandwidth, respond to connectivity changes, and optimize their download strategy—all without losing progress or wasting bandwidth.

## Alignment with Product Vision

From `product.md`:

> **Problem Statement**: "Many learners face barriers: Unreliable or limited internet connectivity, high data costs in certain regions, need to access course materials during commutes or travel"

> **Core Features - Download Manager**: "Download complete courses with all materials, Track download progress and status, Manage storage and downloaded content"

Currently, the download manager tracks progress but offers limited control once downloads start. This feature directly addresses:

- **Reliability** - Users can pause during unstable connections and resume when stable
- **Cost Efficiency** - Pause downloads to avoid exceeding data caps during expensive hours
- **User Experience** - Intuitive controls give users confidence and flexibility
- **Bandwidth Management** - Stop low-priority downloads to prioritize urgent ones
- **Recovery** - Resume interrupted downloads without starting over

## Problem Statement

### Current Limitations

1. **No User Control During Download**: Once started, downloads continue until completion or application closure
2. **Bandwidth Conflicts**: Users cannot pause downloads to free bandwidth for urgent tasks
3. **Connection Instability**: Poor connections result in slow downloads with no ability to pause and retry later
4. **Data Cost Management**: Users in metered networks cannot pause downloads during expensive hours
5. **Lost Progress on Cancel**: Closing the app loses all download progress, wasting bandwidth and time
6. **Multi-Download Conflicts**: No way to pause one download to prioritize another

### Target User Scenarios

**Scenario 1: User with Metered Connection**
- Downloads large course with 24 lecture videos (5GB total)
- Realizes download is consuming limited daily data allowance
- **Current**: Must cancel entire download or let it continue
- **Desired**: Pause download immediately, resume tonight during unlimited hours

**Scenario 2: User with Unstable Connection**
- Starts download on slow WiFi, getting 200 KB/s
- Connection occasionally drops, causing retries and delays
- **Current**: Download struggles through, taking hours with frequent stalls
- **Desired**: Pause download now, resume later on faster connection (work/cafe)

**Scenario 3: User Prioritizing Downloads**
- Downloading multiple courses simultaneously
- Needs urgent access to one specific course
- **Current**: All downloads compete for bandwidth equally
- **Desired**: Pause other downloads, let priority download complete quickly

**Scenario 4: User with Schedule Constraints**
- Starts 3GB video download before leaving for meeting
- Meeting starts in 10 minutes, download needs 30 minutes
- **Current**: Download continues, wasting bandwidth while away
- **Desired**: Pause download, resume when back at desk

**Scenario 5: Accidental Download**
- Accidentally clicks download on wrong course
- Download begins immediately (large course with videos)
- **Current**: Must cancel and lose partial progress, or let it complete
- **Desired**: Stop download permanently with option to clean up partial files

## Requirements

### REQ-1: Pause Active Downloads

**User Story**: As a user with an active download, I want to pause the download temporarily, so that I can free bandwidth, switch networks, or manage data costs without losing progress.

#### Acceptance Criteria (EARS Format)

1. WHEN user clicks "Pause" button during active download THEN system SHALL immediately halt all download operations
2. WHEN download is paused THEN system SHALL save current download state to database including:
   - Downloaded bytes for each file
   - Completed files list
   - Pending files queue
   - Video download progress per video
3. WHEN download is paused THEN UI SHALL display "Paused" status with timestamp of pause
4. WHEN download is paused THEN system SHALL release network connections gracefully
5. IF video download is in progress THEN system SHALL complete current video chunk before pausing
6. WHEN download is paused THEN system SHALL persist state such that resume is possible after app restart
7. IF multiple downloads are active THEN each download SHALL be pausable independently

**Priority**: P0 (Critical)

---

### REQ-2: Resume Paused Downloads

**User Story**: As a user with a paused download, I want to resume the download from where it stopped, so that I don't waste bandwidth re-downloading completed content.

#### Acceptance Criteria

1. WHEN user clicks "Resume" button on paused download THEN system SHALL restore download state from database
2. WHEN download resumes THEN system SHALL skip already-downloaded files
3. WHEN resuming video downloads THEN system SHALL continue from next incomplete video
4. IF resumed file is partially downloaded THEN system SHALL use HTTP Range requests to continue from byte offset
5. WHEN resume starts THEN UI SHALL update status from "Paused" to "Downloading"
6. WHEN all remaining files complete THEN system SHALL mark download as complete
7. IF download was paused across app restart THEN resume SHALL work identically
8. WHEN resuming THEN system SHALL verify integrity of existing files before continuing

**Priority**: P0 (Critical)

---

### REQ-3: Stop/Cancel Downloads

**User Story**: As a user, I want to permanently stop an unwanted download and optionally clean up partial files, so that I can free storage space and remove downloads I no longer need.

#### Acceptance Criteria

1. WHEN user clicks "Stop" button on active or paused download THEN system SHALL permanently cancel download
2. WHEN download is stopped THEN system SHALL present option: "Keep partial files" or "Delete all files"
3. IF user chooses "Delete all files" THEN system SHALL remove all downloaded materials and videos
4. IF user chooses "Keep partial files" THEN system SHALL mark download as "Stopped" but retain files
5. WHEN download is stopped THEN system SHALL remove download from active queue
6. WHEN download is stopped THEN database course record SHALL update: `download_status = 'stopped'`
7. WHEN stopped download with partial files EXISTS THEN user SHALL be able to restart download from beginning
8. IF video downloads are in progress THEN system SHALL cancel yt-dlp processes gracefully

**Priority**: P0 (Critical)

---

### REQ-4: Download State Persistence

**User Story**: As a system, I need to persist download state across application sessions, so that users can pause, close the app, and resume downloads later.

#### Acceptance Criteria

1. WHEN download is paused THEN system SHALL save state to `download_state` database table including:
   - Course ID
   - Total files count and completed count
   - List of completed file paths
   - Current download position (file index, byte offset)
   - Video download queue and completed videos
   - Pause timestamp
2. WHEN application starts THEN system SHALL detect incomplete downloads and offer to resume
3. WHEN app crashes during download THEN system SHALL auto-detect incomplete state on restart
4. WHEN download state is saved THEN system SHALL use database transactions for atomicity
5. IF application restarts multiple times THEN resume SHALL work from most recent saved state
6. WHEN download completes THEN system SHALL clean up saved state from database

**Priority**: P0 (Critical)

---

### REQ-5: Download Control UI

**User Story**: As a user, I want clear, accessible controls to pause, stop, and resume downloads, so that I can manage downloads without confusion.

#### Acceptance Criteria

1. WHEN download is active THEN UI SHALL display "Pause" and "Stop" buttons
2. WHEN download is paused THEN UI SHALL display "Resume" and "Stop" buttons
3. WHEN download is stopped THEN UI SHALL display "Restart" button (clears previous state)
4. WHEN user hovers over buttons THEN UI SHALL show tooltips explaining each action
5. WHEN download is paused THEN UI SHALL display "Paused" badge with time elapsed since pause
6. IF download has partial progress THEN UI SHALL display "X% complete" with "Resume Available" indicator
7. WHEN stop action is triggered THEN UI SHALL show confirmation dialog: "Stop download? Choose action below."
8. WHEN user is viewing course list THEN paused downloads SHALL show distinct visual indicator

**Priority**: P1 (High)

---

### REQ-6: Progress Tracking with Control Actions

**User Story**: As a user managing downloads, I want to see accurate progress that accounts for paused time and remaining work, so that I can make informed decisions.

#### Acceptance Criteria

1. WHEN download is active THEN system SHALL display:
   - Overall progress percentage
   - Downloaded size / Total size
   - Current download speed
   - Estimated time remaining
2. WHEN download is paused THEN system SHALL display:
   - Progress frozen at pause point
   - "Paused" label instead of speed/ETA
   - Time paused (e.g., "Paused 2 hours ago")
3. WHEN download resumes THEN system SHALL recalculate ETA based on remaining files
4. WHEN calculating progress THEN system SHALL account for both course materials and videos
5. WHEN multiple downloads exist THEN each SHALL display independent progress
6. IF partial files exist THEN progress SHALL accurately reflect already-downloaded content

**Priority**: P1 (High)

---

### REQ-7: Video Download Control Integration

**User Story**: As a user downloading course videos, I want pause/stop/resume controls to work seamlessly with video downloads, so that large video files don't block my bandwidth control.

#### Acceptance Criteria

1. WHEN user pauses download with active video download THEN system SHALL:
   - Complete current yt-dlp video chunk (up to 5 seconds wait)
   - Cancel yt-dlp process gracefully
   - Save completed videos list
   - Mark current video as "incomplete" if partially downloaded
2. WHEN user resumes video download THEN system SHALL:
   - Skip all completed videos
   - Re-download incomplete video from beginning (yt-dlp limitation)
   - Continue with remaining videos in queue
3. WHEN user stops video download THEN system SHALL:
   - Kill all yt-dlp processes
   - Optionally delete partial video files
4. IF video download fails during resume THEN system SHALL retry up to 3 times
5. WHEN video download is paused THEN UI SHALL indicate "Video 5/24 paused"

**Priority**: P0 (Critical)

---

### REQ-8: Graceful Network Handling

**User Story**: As a system, I need to handle network disconnections and reconnections gracefully during pause/resume operations, so that user control actions don't cause errors or data corruption.

#### Acceptance Criteria

1. WHEN user pauses download THEN system SHALL close all HTTP connections within 5 seconds
2. WHEN user resumes download THEN system SHALL verify network connectivity before starting
3. IF network is unavailable during resume THEN system SHALL show error: "No internet connection. Resume when connected."
4. WHEN network drops during active download THEN system SHALL auto-pause with notification
5. WHEN network reconnects after auto-pause THEN system SHALL offer to resume automatically
6. WHEN user manually pauses during network issue THEN system SHALL not attempt reconnection until manual resume
7. IF resume fails due to network error THEN system SHALL retry up to 3 times before re-pausing

**Priority**: P1 (High)

---

### REQ-9: Multiple Download Management

**User Story**: As a user downloading multiple courses, I want to control each download independently, so that I can prioritize critical downloads without affecting others.

#### Acceptance Criteria

1. WHEN multiple downloads are active THEN each SHALL have independent pause/stop/resume controls
2. WHEN user pauses one download THEN other active downloads SHALL continue unaffected
3. WHEN user stops one download THEN other downloads SHALL not be interrupted
4. WHEN user has multiple paused downloads THEN each SHALL display individual resume button
5. IF user resumes multiple downloads THEN system SHALL respect concurrency limits (max 3 concurrent)
6. WHEN all downloads are paused THEN UI SHALL display "All downloads paused" summary
7. WHEN user clicks "Resume All" THEN system SHALL resume all paused downloads simultaneously

**Priority**: P2 (Medium)

---

## Non-Functional Requirements

### NFR-1: Performance

- **Pause Response Time**: SHALL complete pause action within 5 seconds of user click
- **Resume Speed**: SHALL restore download state and start downloading within 2 seconds
- **State Persistence**: Database writes SHALL complete within 500ms
- **UI Responsiveness**: Control buttons SHALL remain responsive even during active downloads
- **Memory Efficiency**: Paused downloads SHALL not consume memory (state persisted to disk)
- **File Integrity**: Resumed downloads SHALL verify file integrity before continuing (checksum/size)

**Priority**: P0 (Critical)

---

### NFR-2: Code Architecture and Modularity

- **Single Responsibility**:
  - `download_controller.rs`: Orchestrate pause/stop/resume actions
  - `download_state.rs`: Persist and restore download state to/from database
  - `download_manager.rs`: Extend existing manager with control methods

- **Modular Design**:
  - Download control SHALL be added to existing download system without breaking current functionality
  - Pause/resume logic SHALL work for both course materials and videos

- **Clear Interfaces**:
  - Tauri commands: `pause_download`, `resume_download`, `stop_download`, `get_download_state`
  - Database functions: `save_download_state`, `restore_download_state`, `delete_download_state`

- **State Machine**:
  - Download states: `active`, `paused`, `stopped`, `completed`, `failed`
  - Valid transitions: active ↔ paused, active → stopped, paused → stopped, paused → active

**Priority**: P0 (Critical)

---

### NFR-3: Security

- **Input Validation**: All course IDs and file paths SHALL be validated before state operations
- **Path Safety**: Resumed downloads SHALL verify file paths are within allowed storage directory
- **State Integrity**: Download state SHALL use database transactions to prevent corruption
- **Process Safety**: yt-dlp processes SHALL be killed safely without orphaned processes
- **File Verification**: Resumed downloads SHALL verify existing files match expected size/checksum

**Priority**: P0 (Critical)

---

### NFR-4: Reliability

- **Atomic Operations**: Pause/resume state changes SHALL use database transactions
- **Crash Recovery**: Incomplete downloads SHALL be detected and resumable after crash
- **Partial File Handling**: Partially downloaded files SHALL be validated before resume
- **Graceful Degradation**: IF state restore fails, system SHALL offer fresh download start
- **Data Consistency**: Download progress SHALL always match actual file state

**Priority**: P0 (Critical)

---

### NFR-5: Usability

- **Intuitive Controls**: Users SHALL understand pause/stop/resume without documentation
- **Clear Feedback**: Every control action SHALL show immediate visual feedback
- **Confirmation Dialogs**: Destructive actions (stop with delete) SHALL require confirmation
- **Status Visibility**: Paused downloads SHALL be clearly distinguishable from active ones
- **Resume Affordance**: Presence of "Resume" button SHALL clearly indicate resumable downloads
- **Error Messages**: Network or resume errors SHALL provide actionable user guidance

**Priority**: P1 (High)

---

### NFR-6: Compatibility

- **Cross-Platform**: Pause/resume SHALL work on Windows, macOS, and Linux
- **Backward Compatibility**: Existing downloads without state SHALL complete normally
- **Database Migration**: New `download_state` table SHALL be added via migration
- **Video Integration**: SHALL work with existing yt-dlp video download system
- **HTTP Range Support**: SHALL handle servers that don't support byte-range requests gracefully

**Priority**: P1 (High)

---

## Technical Constraints

1. **HTTP Range Requests**: Requires server support for resume (MIT OCW CDN supports this)
2. **yt-dlp Limitations**: yt-dlp doesn't support mid-file resume, must restart incomplete videos
3. **Database Schema**: Requires new `download_state` table with state persistence
4. **File System**: Partial files must remain on disk for resume functionality
5. **Concurrency**: Tokio channels and mutexes required for thread-safe pause/resume
6. **State Storage**: SQLite database must store serialized download state (JSON or binary)

## Out of Scope (For This Iteration)

1. **Download Scheduling**: Schedule downloads for specific times (e.g., "resume at midnight")
2. **Bandwidth Throttling**: Limit download speed to specific rate
3. **Selective Resume**: Choose specific files to resume (all-or-nothing approach)
4. **Download Prioritization**: Automatic priority based on user preferences
5. **Background Downloads**: Continue downloads when app is minimized/closed
6. **Peer-to-Peer Resume**: Resume from different CDN/mirror server
7. **Progress Notifications**: Desktop notifications for pause/resume events
8. **Download History**: Log of all pause/stop/resume actions

## Success Metrics

1. **Adoption**: 40% of users pause/resume at least one download within 1 month
2. **Resume Success Rate**: 95% of resume attempts succeed without re-downloading
3. **User Satisfaction**: Positive feedback on download control flexibility
4. **Bandwidth Savings**: Average 30% bandwidth reduction for users with interrupted downloads
5. **Completion Rate**: Paused downloads have 80% eventual completion rate
6. **Performance**: Pause/resume actions complete within target timeframes (5s/2s)

## Dependencies

### External Dependencies
- **HTTP Range Support**: MIT OCW CDN must support `Range` headers for partial downloads
- **yt-dlp**: Video downloads use existing yt-dlp integration

### Internal Dependencies
- **Existing `downloader.rs`**: Extend with pause/resume/stop methods
- **Existing `video_downloader.rs`**: Add pause/resume capabilities for video downloads
- **Existing `db.rs`**: Add new `download_state` table and functions
- **Existing UI**: Add pause/stop/resume buttons to download progress UI
- **Course Download Feature**: Requires completed course download functionality

## Future Enhancements

1. **Smart Resume**: Auto-resume when network improves or becomes cheaper
2. **Download Queue Management**: Pause entire queue with one action
3. **Bandwidth Scheduling**: Download only during specified time windows
4. **Progressive Resume**: Resume highest-priority files first
5. **Download Templates**: Save pause/resume patterns as templates
6. **Cloud State Sync**: Sync download state across multiple devices
7. **Download Analytics**: Track pause reasons and resume patterns
8. **Intelligent Pausing**: Auto-pause on detected network congestion
9. **Resume from Mirror**: Attempt resume from alternative CDN if primary fails
10. **Partial File Verification**: Checksum verification for partial downloads

## Assumptions

1. MIT OCW CDN supports HTTP Range requests (standard for modern CDNs)
2. SQLite database can efficiently store and retrieve download state
3. Users will pause downloads intentionally, not as primary workflow
4. Most pauses will be short-term (hours, not days)
5. Partial files on disk are acceptable for resume functionality
6. Users have sufficient disk space for partial downloads
7. Network interruptions are common enough to warrant this feature
