import { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { Course } from '../types';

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
    <div style={{ padding: '20px' }}>
      <h2>Downloaded Courses</h2>

      <button onClick={loadDownloads} disabled={loading}>
        {loading ? 'Loading...' : 'Refresh'}
      </button>

      <div style={{ marginTop: '20px' }}>
        {downloads.length === 0 ? (
          <p>No downloaded courses yet.</p>
        ) : (
          <div style={{ display: 'grid', gap: '15px' }}>
            {downloads.map((course) => (
              <div
                key={course.id}
                style={{
                  border: '1px solid #ccc',
                  borderRadius: '8px',
                  padding: '15px',
                  backgroundColor: course.downloaded ? '#e8f5e9' : '#fff3e0',
                }}
              >
                <h3>{course.title}</h3>
                <p><strong>Course ID:</strong> {course.course_id}</p>
                <p><strong>Department:</strong> {course.department}</p>
                <p><strong>Status:</strong> {course.downloaded ? '✓ Downloaded' : '⏳ Pending'}</p>
                {course.download_path && (
                  <p><strong>Location:</strong> {course.download_path}</p>
                )}
              </div>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}
