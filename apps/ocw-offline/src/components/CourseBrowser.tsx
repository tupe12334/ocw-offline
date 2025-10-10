import { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { CourseInfo, VideoInfo, VideoDownloadProgress } from '../types';
import { CacheIndicator } from './CacheIndicator';
import { useCacheStatus } from '../hooks/useCacheStatus';
import { fetchCourses as fetchCoursesFromSDK } from '../ocwClient';

export function CourseBrowser() {
  const [courses, setCourses] = useState<CourseInfo[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [filter, setFilter] = useState({ level: '', department: '', search: '' });
  const { refetch: refetchMetadata } = useCacheStatus();

  // Video download state
  const [includeVideos, setIncludeVideos] = useState(false);
  const [downloadingVideos, setDownloadingVideos] = useState<Record<string, boolean>>({});
  const [videoProgress, setVideoProgress] = useState<Record<string, VideoDownloadProgress | null>>({});

  // Load cached courses on mount
  useEffect(() => {
    loadCachedCourses();
    checkAutoSync();
  }, []);

  const loadCachedCourses = async () => {
    try {
      const cachedCourses = await invoke<CourseInfo[]>('load_cached_courses');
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

  const filteredCourses = courses.filter(course => {
    const matchesLevel = !filter.level || course.level === filter.level;
    const matchesDept = !filter.department || course.department.includes(filter.department);
    const matchesSearch = !filter.search ||
      course.title.toLowerCase().includes(filter.search.toLowerCase()) ||
      course.course_id.toLowerCase().includes(filter.search.toLowerCase());
    return matchesLevel && matchesDept && matchesSearch;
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

      <div style={{ marginBottom: '20px', display: 'flex', gap: '10px' }}>
        <input
          type="text"
          placeholder="Search courses..."
          value={filter.search}
          onChange={(e) => setFilter({ ...filter, search: e.target.value })}
          style={{
            flex: 1,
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
      </div>

      <div style={{ display: 'grid', gap: '15px' }}>
        {filteredCourses.length === 0 && !loading && (
          <p>No courses found. Click "Refresh Courses" to load from MIT OCW.</p>
        )}

        {filteredCourses.map((course) => {
          const isDownloadingVideos = downloadingVideos[course.course_id];
          const progress = videoProgress[course.course_id];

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

              <div style={{ marginTop: '10px', display: 'flex', gap: '10px' }}>
                <button
                  onClick={() => handleDownload(course.url, course.course_id)}
                  disabled={isDownloadingVideos}
                >
                  {isDownloadingVideos ? 'Downloading Videos...' : 'Download Course'}
                </button>
                <a
                  href={course.url}
                  target="_blank"
                  rel="noopener noreferrer"
                  style={{ color: 'var(--link-color)' }}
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
