import { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { Course } from '../types/Course';
import { VideoInfo } from '../types/VideoInfo';
import { VideoDownloadProgress } from '../types/VideoDownloadProgress';
import { DownloadState } from '../types/DownloadState';
import { CacheIndicator } from './CacheIndicator';
import { useCacheStatus } from '../hooks/useCacheStatus';
import { fetchCourses as fetchCoursesFromSDK } from '../ocw/fetchCourses';

export function CourseBrowser() {
  const [courses, setCourses] = useState<Course[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [filter, setFilter] = useState({ level: '', department: '', search: '', showOnlyDownloaded: false });
  const { refetch: refetchMetadata } = useCacheStatus();

  // Video download state
  const [includeVideos, setIncludeVideos] = useState(false);
  const [downloadingVideos, setDownloadingVideos] = useState<Record<string, boolean>>({});
  const [videoProgress, setVideoProgress] = useState<Record<string, VideoDownloadProgress | null>>({});

  // Download control state
  const [downloadStates, setDownloadStates] = useState<Record<number, DownloadState>>({});
  const [actionInProgress, setActionInProgress] = useState<Record<number, boolean>>({});

  // Load cached courses on mount
  useEffect(() => {
    loadCachedCourses();
    checkAutoSync();
    loadDownloadStates();

    // Poll download states every 2 seconds
    const interval = setInterval(loadDownloadStates, 2000);
    return () => clearInterval(interval);
  }, []);

  const loadDownloadStates = async () => {
    try {
      const states = await invoke<DownloadState[]>('get_download_states');
      const statesMap: Record<number, DownloadState> = {};
      states.forEach(state => {
        statesMap[state.course_id] = state;
      });
      setDownloadStates(statesMap);
    } catch (err) {
      console.error('Failed to load download states:', err);
    }
  };

  const loadCachedCourses = async () => {
    try {
      const cachedCourses = await invoke<Course[]>('load_cached_courses');
      setCourses(cachedCourses);
    } catch (err) {
      console.error('Failed to load cached courses:', err);
      // Not a critical error - user can still fetch fresh
    }
  };

  const checkAutoSync = async () => {
    try {
      const result = await invoke<{ should_sync: boolean, metadata: unknown }>('check_and_auto_sync');

      if (result.should_sync) {
        // Auto-fetch in background (non-blocking)
        setTimeout(() => handleManualRefresh(), 100);
      }
    } catch (err) {
      console.error('Auto-sync check failed:', err);
    }
  };

  const handleManualRefresh = async () => {
    setLoading(true);
    setError(null);

    try {
      // Fetch courses using ocw-sdk
      const fetchedCourses = await fetchCoursesFromSDK();

      // Save to database
      await invoke('save_courses', { courses: fetchedCourses });

      // Reload from cache
      await loadCachedCourses();
      refetchMetadata();

      alert(`Successfully synced ${fetchedCourses.length} courses`);
    } catch (err) {
      setError(String(err));
      console.error('Manual refresh failed:', err);
    } finally {
      setLoading(false);
    }
  };

  const handleDownload = async (courseUrl: string, courseId: string, dbId: number) => {
    try {
      // Download course materials
      const result = await invoke<string>('download_course', { courseUrl });
      alert(result);

      // Reload courses to update downloaded status
      await loadCachedCourses();

      // If include videos is checked, download videos
      if (includeVideos) {
        await handleDownloadVideos(courseUrl, courseId, dbId);
      }
    } catch (err) {
      alert(`Error: ${String(err)}`);
    }
  };

  const handleDownloadVideos = async (courseUrl: string, courseId: string, dbId: number) => {
    const courseSlug = courseUrl.split('/').filter(Boolean).pop() || courseId;

    try {
      setDownloadingVideos(prev => ({ ...prev, [courseId]: true }));

      // First, detect and save video metadata
      const videos = await invoke<VideoInfo[]>('detect_course_videos', {
        courseUrl,
        courseId: dbId,
      });

      if (videos.length === 0) {
        alert('No videos found for this course');
        setDownloadingVideos(prev => ({ ...prev, [courseId]: false }));
        return;
      }

      alert(`Found ${videos.length} videos. Starting download...`);

      // Download videos
      const downloadResult = await invoke<string>('download_course_videos', {
        courseId: dbId,
        courseSlug,
      });

      alert(downloadResult);
    } catch (err) {
      alert(`Video download error: ${String(err)}`);
    } finally {
      setDownloadingVideos(prev => ({ ...prev, [courseId]: false }));
      setVideoProgress(prev => ({ ...prev, [courseId]: null }));
    }
  };

  // Download control handlers
  const handlePause = async (courseId: number) => {
    setActionInProgress(prev => ({ ...prev, [courseId]: true }));
    try {
      await invoke('pause_download', { courseId });
      await loadDownloadStates();
    } catch (err) {
      alert(`Failed to pause: ${String(err)}`);
    } finally {
      setActionInProgress(prev => ({ ...prev, [courseId]: false }));
    }
  };

  const handleResume = async (courseId: number) => {
    setActionInProgress(prev => ({ ...prev, [courseId]: true }));
    try {
      await invoke('resume_download', { courseId });
      await loadDownloadStates();
    } catch (err) {
      alert(`Failed to resume: ${String(err)}`);
    } finally {
      setActionInProgress(prev => ({ ...prev, [courseId]: false }));
    }
  };

  const handleStop = async (courseId: number, deleteFiles: boolean) => {
    const confirmMessage = deleteFiles
      ? 'Stop download and delete all partial files?'
      : 'Stop download but keep partial files for later?';

    if (!window.confirm(confirmMessage)) {
      return;
    }

    setActionInProgress(prev => ({ ...prev, [courseId]: true }));
    try {
      await invoke('stop_download', { courseId, deleteFiles });
      await loadDownloadStates();
    } catch (err) {
      alert(`Failed to stop: ${String(err)}`);
    } finally {
      setActionInProgress(prev => ({ ...prev, [courseId]: false }));
    }
  };

  const formatTimeSince = (timestamp: string | null): string => {
    if (!timestamp) return '';
    const date = new Date(timestamp);
    const now = new Date();
    const diffMs = now.getTime() - date.getTime();
    const diffMins = Math.floor(diffMs / 60000);
    const diffHours = Math.floor(diffMins / 60);
    const diffDays = Math.floor(diffHours / 24);

    if (diffDays > 0) return `${diffDays} day${diffDays > 1 ? 's' : ''} ago`;
    if (diffHours > 0) return `${diffHours} hour${diffHours > 1 ? 's' : ''} ago`;
    if (diffMins > 0) return `${diffMins} minute${diffMins > 1 ? 's' : ''} ago`;
    return 'just now';
  };

  const filteredCourses = courses.filter(course => {
    const matchesLevel = !filter.level || course.level === filter.level;
    const matchesDept = !filter.department || course.department.includes(filter.department);
    const matchesSearch = !filter.search ||
      course.title.toLowerCase().includes(filter.search.toLowerCase()) ||
      course.course_id.toLowerCase().includes(filter.search.toLowerCase());
    const matchesDownloaded = !filter.showOnlyDownloaded || course.downloaded;
    return matchesLevel && matchesDept && matchesSearch && matchesDownloaded;
  });

  return (
    <div className="course-browser-container">
      <h2 className="course-browser-title">MIT OpenCourseWare - Course Browser</h2>

      <CacheIndicator />

      <div className="action-buttons-row">
        <button className="action-buttons-row" onClick={handleManualRefresh} disabled={loading}>
          {loading ? 'Refreshing...' : '🔄 Refresh Courses'}
        </button>

        <label className="action-buttons-row">
          <input
            className="action-buttons-row"
            type="checkbox"
            checked={includeVideos}
            onChange={(e) => setIncludeVideos(e.target.checked)}
          />
          <span className="action-buttons-row">Include videos when downloading (uses rustube)</span>
        </label>
      </div>

      {error && (
        <div className="error-container">
          Error: {error}
        </div>
      )}

      <div className="search-filters-row">
        <input
          className="search-input"
          type="text"
          placeholder="Search courses..."
          value={filter.search}
          onChange={(e) => setFilter({ ...filter, search: e.target.value })}
        />
        <select
          className="filter-select"
          value={filter.level}
          onChange={(e) => setFilter({ ...filter, level: e.target.value })}
        >
          <option className="filter-select" value="">All Levels</option>
          <option className="filter-select" value="Undergraduate">Undergraduate</option>
          <option className="filter-select" value="Graduate">Graduate</option>
          <option className="filter-select" value="Non-Credit">Non-Credit</option>
        </select>
        <input
          className="filter-select"
          type="text"
          placeholder="Department..."
          value={filter.department}
          onChange={(e) => setFilter({ ...filter, department: e.target.value })}
        />
        <label className="action-buttons-row">
          <input
            className="action-buttons-row"
            type="checkbox"
            checked={filter.showOnlyDownloaded}
            onChange={(e) => setFilter({ ...filter, showOnlyDownloaded: e.target.checked })}
          />
          <span className="action-buttons-row">Show only downloaded</span>
        </label>
      </div>

      <div className="course-list">
        {filteredCourses.length === 0 && !loading && (
          <p className="no-downloads-message">
            {filter.showOnlyDownloaded
              ? 'No downloaded courses found. Download some courses to see them here.'
              : 'No courses found. Click "Refresh Courses" to load from MIT OCW.'}
          </p>
        )}

        {filteredCourses.map((course) => {
          const isDownloadingVideos = downloadingVideos[course.course_id];
          const progress = videoProgress[course.course_id];

          // Get download state using the database ID
          const downloadState = downloadStates[course.id];
          const isActionDisabled = actionInProgress[course.id];

          return (
            <div
              key={course.course_id}
              className="course-card"
            >
              <h3 className="course-card-title">{course.title}</h3>
              <p className="course-card-info-row"><strong className="course-card-label">Course ID:</strong> {course.course_id}</p>
              <p className="course-card-info-row"><strong className="course-card-label">Department:</strong> {course.department}</p>
              <p className="course-card-info-row"><strong className="course-card-label">Level:</strong> {course.level}</p>
              {course.description && <p className="course-card-description">{course.description}</p>}

              {/* Download state indicator */}
              {downloadState && (
                <div className={`download-state-container ${
                  downloadState.status === 'active' ? 'download-state-active' :
                  downloadState.status === 'paused' ? 'download-state-paused' :
                  downloadState.status === 'failed' ? 'download-state-failed' :
                  ''
                }`}>
                  <p className="course-card-info-row"><strong className="course-card-label">📦 Download Status: </strong>
                    <span className={`download-status-text ${
                      downloadState.status === 'active' ? 'download-status-active' :
                      downloadState.status === 'paused' ? 'download-status-paused' :
                      downloadState.status === 'failed' ? 'download-status-failed' :
                      ''
                    }`}>
                      {downloadState.status}
                    </span>
                  </p>

                  {downloadState.status === 'paused' && downloadState.paused_at && (
                    <p className="download-paused-info">
                      ⏸️ Paused {formatTimeSince(downloadState.paused_at)}
                    </p>
                  )}

                  {(downloadState.status === 'active' || downloadState.status === 'paused') && (
                    <div className="download-progress-info">
                      <p className="course-card-info-row">
                        📄 Files: {downloadState.completed_files}/{downloadState.total_files}
                        {downloadState.total_files > 0 && (
                          <span className="download-progress-percentage"> ({Math.round(downloadState.completed_files / downloadState.total_files * 100)}%)</span>
                        )}
                      </p>
                      {downloadState.include_videos && (
                        <p className="course-card-info-row">
                          📹 Videos: {downloadState.completed_videos}/{downloadState.total_videos}
                          {downloadState.total_videos > 0 && (
                            <span className="download-progress-percentage"> ({Math.round(downloadState.completed_videos / downloadState.total_videos * 100)}%)</span>
                          )}
                        </p>
                      )}
                    </div>
                  )}
                </div>
              )}

              {/* Video download progress */}
              {isDownloadingVideos && (
                <div className="download-progress-container">
                  <p className="course-card-info-row"><strong className="course-card-label">📹 Downloading videos...</strong></p>
                  {progress && (
                    <p className="download-progress-status">
                      Video {progress.current_video}/{progress.total_videos}: {progress.title}
                      {progress.total_bytes && (
                        <span className="download-progress-percentage"> - {progress.percentage.toFixed(1)}%</span>
                      )}
                    </p>
                  )}
                </div>
              )}

              <div className="course-card-actions">
                {/* Show pause/resume/stop buttons based on download state */}
                {downloadState && downloadState.status === 'active' && (
                  <>
                    <button
                      className="btn-pause"
                      onClick={() => handlePause(course.id)}
                      disabled={isActionDisabled}
                    >
                      ⏸️ Pause
                    </button>
                    <button
                      className="btn-stop"
                      onClick={() => handleStop(course.id, false)}
                      disabled={isActionDisabled}
                    >
                      ⏹️ Stop
                    </button>
                  </>
                )}

                {downloadState && downloadState.status === 'paused' && (
                  <>
                    <button
                      className="btn-resume"
                      onClick={() => handleResume(course.id)}
                      disabled={isActionDisabled}
                    >
                      ▶️ Resume
                    </button>
                    <button
                      className="btn-stop-keep"
                      onClick={() => handleStop(course.id, false)}
                      disabled={isActionDisabled}
                    >
                      ⏹️ Stop (Keep Files)
                    </button>
                    <button
                      className="btn-stop-delete"
                      onClick={() => handleStop(course.id, true)}
                      disabled={isActionDisabled}
                    >
                      🗑️ Stop & Delete
                    </button>
                  </>
                )}

                {/* Show download button if no active download state */}
                {(!downloadState || downloadState.status === 'completed' || downloadState.status === 'stopped' || downloadState.status === 'failed') && (
                  <button
                    className="action-buttons-row"
                    onClick={() => handleDownload(course.url, course.course_id, course.id)}
                    disabled={isDownloadingVideos}
                  >
                    {isDownloadingVideos ? 'Downloading Videos...' : 'Download Course'}
                  </button>
                )}

                <a
                  className="course-link"
                  href={course.url}
                  target="_blank"
                  rel="noopener noreferrer"
                >
                  View on MIT OCW
                </a>
              </div>
            </div>
          );
        })}
      </div>
    </div>
  );
}
