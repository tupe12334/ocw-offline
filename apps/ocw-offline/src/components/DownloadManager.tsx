import { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { Course } from '../types/Course';

export function DownloadManager() {
  const [downloads, setDownloads] = useState<Course[]>([]);
  const [loading, setLoading] = useState(false);

  useEffect(() => {
    loadDownloads();
  }, []);

  const loadDownloads = async () => {
    setLoading(true);
    try {
      const result = await invoke<Course[]>('get_all_courses');
      setDownloads(result);
    } catch (err) {
      console.error('Failed to load downloads:', String(err));
    } finally {
      setLoading(false);
    }
  };

  return (
    <div style={{ padding: '20px', color: 'var(--text-primary)' }}>
      <h2 style={{ color: 'var(--text-primary)' }}>Downloaded Courses</h2>

      <button onClick={loadDownloads} disabled={loading}>
        {loading ? 'Loading...' : 'Refresh'}
      </button>

      <div style={{ marginTop: '20px' }}>
        {downloads.length === 0 ? (
          <p style={{ color: 'var(--text-secondary)' }}>No downloaded courses yet.</p>
        ) : (
          <div style={{ display: 'grid', gap: '15px' }}>
            {downloads.map((course) => (
              <div
                key={course.id}
                style={{
                  border: '1px solid var(--border-color)',
                  borderRadius: '8px',
                  padding: '15px',
                  backgroundColor: course.downloaded ? 'var(--bg-success)' : 'var(--bg-warning)',
                  color: 'var(--text-primary)',
                }}
              >
                <h3 style={{ color: 'var(--text-primary)' }}>{course.title}</h3>
                <p><strong>Course ID:</strong> {course.course_id}</p>
                <p><strong>Department:</strong> {course.department}</p>
                <p><strong>Status:</strong> {course.downloaded ? '✓ Downloaded' : '⏳ Pending'}</p>
                {course.download_path && (
                  <p style={{ fontSize: '0.9em', color: 'var(--text-secondary)' }}>
                    <strong>Location:</strong> {course.download_path}
                  </p>
                )}
              </div>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}
