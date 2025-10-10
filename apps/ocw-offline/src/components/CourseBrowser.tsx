import { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { Course, VideoInfo, VideoDownloadProgress, DownloadState } from '../types';
import { CacheIndicator } from './CacheIndicator';
import { useCacheStatus } from '../hooks/useCacheStatus';
import { fetchCourses as fetchCoursesFromSDK } from '../ocwClient';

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
      const result = await invoke<{ should_sync: boolean, metadata: any }>('check_and_auto_sync');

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

  const handleDownload = async (courseUrl: string, courseId: string) => {
    try {
      // Download course materials
      const result = await invoke<string>('download_course', { courseUrl });
      alert(result);

      // Reload courses to update downloaded status
      await loadCachedCourses();

      // If include videos is checked, download videos
      if (includeVideos) {
        await handleDownloadVideos(courseUrl, courseId);
      }
    } catch (err) {
      alert(`Error: ${String(err)}`);
    }
  };

  const handleDownloadVideos = async (courseUrl: string, courseId: string) => {
    const courseSlug = courseUrl.split('/').filter(Boolean).pop() || courseId;

    try {
      setDownloadingVideos(prev => ({ ...prev, [courseId]: true }));

      // First, detect and save video metadata
      const videos = await invoke<VideoInfo[]>('detect_course_videos', {
        courseUrl,
        courseId: 1, // TODO: Get actual course DB ID
      });

      if (videos.length === 0) {
        alert('No videos found for this course');
        setDownloadingVideos(prev => ({ ...prev, [courseId]: false }));
        return;
      }

      alert(`Found ${videos.length} videos. Starting download...`);

      // Download videos
      const downloadResult = await invoke<string>('download_course_videos', {
        courseId: 1, // TODO: Get actual course DB ID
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
    <div style={{ padding: '20px' }}>
      <h2>MIT OpenCourseWare - Course Browser</h2>

      <CacheIndicator />

      <div style={{ marginBottom: '20px', marginTop: '20px', display: 'flex', gap: '20px', alignItems: 'center' }}>
        <button onClick={handleManualRefresh} disabled={loading}>
          {loading ? 'Refreshing...' : '🔄 Refresh Courses'}
        </button>

        <label style={{ display: 'flex', alignItems: 'center', gap: '8px', cursor: 'pointer' }}>
          <input
            type="checkbox"
            checked={includeVideos}
            onChange={(e) => setIncludeVideos(e.target.checked)}
          />
          <span>Include videos when downloading (uses rustube)</span>
        </label>
      </div>

      {error && (
        <div style={{ color: 'red', marginBottom: '20px' }}>
          Error: {error}
        </div>
      )}

      <div style={{ marginBottom: '20px', display: 'flex', gap: '10px', flexWrap: 'wrap', alignItems: 'center' }}>
        <input
          type="text"
          placeholder="Search courses..."
          value={filter.search}
          onChange={(e) => setFilter({ ...filter, search: e.target.value })}
          style={{
            flex: 1,
            minWidth: '200px',
            padding: '8px',
            backgroundColor: 'var(--button-bg)',
            color: 'var(--button-text)',
            border: '1px solid var(--border-color)',
          }}
        />
        <select
          value={filter.level}
          onChange={(e) => setFilter({ ...filter, level: e.target.value })}
          style={{
            padding: '8px',
            backgroundColor: 'var(--button-bg)',
            color: 'var(--button-text)',
            border: '1px solid var(--border-color)',
          }}
        >
          <option value="">All Levels</option>
          <option value="Undergraduate">Undergraduate</option>
          <option value="Graduate">Graduate</option>
          <option value="Non-Credit">Non-Credit</option>
        </select>
        <input
          type="text"
          placeholder="Department..."
          value={filter.department}
          onChange={(e) => setFilter({ ...filter, department: e.target.value })}
          style={{
            padding: '8px',
            backgroundColor: 'var(--button-bg)',
            color: 'var(--button-text)',
            border: '1px solid var(--border-color)',
          }}
        />
        <label style={{ display: 'flex', alignItems: 'center', gap: '8px', cursor: 'pointer', whiteSpace: 'nowrap' }}>
          <input
            type="checkbox"
            checked={filter.showOnlyDownloaded}
            onChange={(e) => setFilter({ ...filter, showOnlyDownloaded: e.target.checked })}
          />
          <span>Show only downloaded</span>
        </label>
      </div>

      <div style={{ display: 'grid', gap: '15px' }}>
        {filteredCourses.length === 0 && !loading && (
          <p>
            {filter.showOnlyDownloaded
              ? 'No downloaded courses found. Download some courses to see them here.'
              : 'No courses found. Click "Refresh Courses" to load from MIT OCW.'}
          </p>
        )}

        {filteredCourses.map((course) => {
          const isDownloadingVideos = downloadingVideos[course.course_id];
          const progress = videoProgress[course.course_id];

          // Get download state (use courseId 1 for now - TODO: map course_id to DB id)
          const downloadState = downloadStates[1]; // Temporary: using hardcoded ID
          const isActionDisabled = actionInProgress[1]; // Temporary: using hardcoded ID

          return (
            <div
              key={course.course_id}
              style={{
                border: '1px solid var(--border-color)',
                borderRadius: '8px',
                padding: '15px',
                backgroundColor: 'var(--bg-tertiary)',
                color: 'var(--text-primary)',
              }}
            >
              <h3 style={{ color: 'var(--text-primary)' }}>{course.title}</h3>
              <p><strong>Course ID:</strong> {course.course_id}</p>
              <p><strong>Department:</strong> {course.department}</p>
              <p><strong>Level:</strong> {course.level}</p>
              {course.description && <p>{course.description}</p>}

              {/* Download state indicator */}
              {downloadState && (
                <div style={{
                  marginTop: '10px',
                  padding: '10px',
                  backgroundColor: downloadState.status === 'active' ? 'var(--bg-secondary)' :
                                  downloadState.status === 'paused' ? '#404040' :
                                  'var(--bg-secondary)',
                  borderRadius: '4px',
                  border: `2px solid ${
                    downloadState.status === 'active' ? '#4CAF50' :
                    downloadState.status === 'paused' ? '#FFA726' :
                    downloadState.status === 'failed' ? '#F44336' :
                    'var(--border-color)'
                  }`
                }}>
                  <p><strong>📦 Download Status: </strong>
                    <span style={{
                      textTransform: 'capitalize',
                      fontWeight: 'bold',
                      color: downloadState.status === 'active' ? '#4CAF50' :
                             downloadState.status === 'paused' ? '#FFA726' :
                             downloadState.status === 'failed' ? '#F44336' :
                             'inherit'
                    }}>
                      {downloadState.status}
                    </span>
                  </p>

                  {downloadState.status === 'paused' && downloadState.paused_at && (
                    <p style={{ fontSize: '0.9em', marginTop: '5px' }}>
                      ⏸️ Paused {formatTimeSince(downloadState.paused_at)}
                    </p>
                  )}

                  {(downloadState.status === 'active' || downloadState.status === 'paused') && (
                    <div style={{ marginTop: '8px', fontSize: '0.9em' }}>
                      <p>
                        📄 Files: {downloadState.completed_files}/{downloadState.total_files}
                        {downloadState.total_files > 0 && (
                          <span> ({Math.round(downloadState.completed_files / downloadState.total_files * 100)}%)</span>
                        )}
                      </p>
                      {downloadState.include_videos && (
                        <p>
                          📹 Videos: {downloadState.completed_videos}/{downloadState.total_videos}
                          {downloadState.total_videos > 0 && (
                            <span> ({Math.round(downloadState.completed_videos / downloadState.total_videos * 100)}%)</span>
                          )}
                        </p>
                      )}
                    </div>
                  )}
                </div>
              )}

              {/* Video download progress */}
              {isDownloadingVideos && (
                <div style={{
                  marginTop: '10px',
                  padding: '10px',
                  backgroundColor: 'var(--bg-secondary)',
                  borderRadius: '4px'
                }}>
                  <p><strong>📹 Downloading videos...</strong></p>
                  {progress && (
                    <p style={{ fontSize: '0.9em' }}>
                      Video {progress.current_video}/{progress.total_videos}: {progress.title}
                      {progress.total_bytes && (
                        <span> - {progress.percentage.toFixed(1)}%</span>
                      )}
                    </p>
                  )}
                </div>
              )}

              <div style={{ marginTop: '10px', display: 'flex', gap: '10px', flexWrap: 'wrap' }}>
                {/* Show pause/resume/stop buttons based on download state */}
                {downloadState?.status === 'active' && (
                  <>
                    <button
                      onClick={() => handlePause(1)} // TODO: use actual course DB ID
                      disabled={isActionDisabled}
                      style={{
                        backgroundColor: '#FFA726',
                        color: 'white',
                      }}
                    >
                      ⏸️ Pause
                    </button>
                    <button
                      onClick={() => handleStop(1, false)} // TODO: use actual course DB ID
                      disabled={isActionDisabled}
                      style={{
                        backgroundColor: '#F44336',
                        color: 'white',
                      }}
                    >
                      ⏹️ Stop
                    </button>
                  </>
                )}

                {downloadState?.status === 'paused' && (
                  <>
                    <button
                      onClick={() => handleResume(1)} // TODO: use actual course DB ID
                      disabled={isActionDisabled}
                      style={{
                        backgroundColor: '#4CAF50',
                        color: 'white',
                      }}
                    >
                      ▶️ Resume
                    </button>
                    <button
                      onClick={() => handleStop(1, false)} // TODO: use actual course DB ID
                      disabled={isActionDisabled}
                      style={{
                        backgroundColor: '#757575',
                        color: 'white',
                      }}
                    >
                      ⏹️ Stop (Keep Files)
                    </button>
                    <button
                      onClick={() => handleStop(1, true)} // TODO: use actual course DB ID
                      disabled={isActionDisabled}
                      style={{
                        backgroundColor: '#F44336',
                        color: 'white',
                      }}
                    >
                      🗑️ Stop & Delete
                    </button>
                  </>
                )}

                {/* Show download button if no active download state */}
                {(!downloadState || downloadState.status === 'completed' || downloadState.status === 'stopped' || downloadState.status === 'failed') && (
                  <button
                    onClick={() => handleDownload(course.url, course.course_id)}
                    disabled={isDownloadingVideos}
                  >
                    {isDownloadingVideos ? 'Downloading Videos...' : 'Download Course'}
                  </button>
                )}

                <a
                  href={course.url}
                  target="_blank"
                  rel="noopener noreferrer"
                  style={{ color: 'var(--link-color)', alignSelf: 'center' }}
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
