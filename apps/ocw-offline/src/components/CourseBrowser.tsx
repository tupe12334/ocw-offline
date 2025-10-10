import { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { CourseInfo } from '../types';
import { CacheIndicator } from './CacheIndicator';
import { useCacheStatus } from '../hooks/useCacheStatus';
import { fetchCourses as fetchCoursesFromSDK } from '../ocwClient';

export function CourseBrowser() {
  const [courses, setCourses] = useState<CourseInfo[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [filter, setFilter] = useState({ level: '', department: '', search: '' });
  const { refetch: refetchMetadata } = useCacheStatus();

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

  const handleDownload = async (courseUrl: string) => {
    try {
      const result = await invoke<string>('download_course', { courseUrl });
      alert(result);
    } catch (err) {
      alert(`Error: ${String(err)}`);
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

      <div style={{ marginBottom: '20px', marginTop: '20px' }}>
        <button onClick={handleManualRefresh} disabled={loading}>
          {loading ? 'Refreshing...' : '🔄 Refresh Courses'}
        </button>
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

        {filteredCourses.map((course) => (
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
            <div style={{ marginTop: '10px', display: 'flex', gap: '10px' }}>
              <button onClick={() => handleDownload(course.url)}>
                Download Course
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
        ))}
      </div>
    </div>
  );
}
