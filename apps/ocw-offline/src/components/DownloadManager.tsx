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
    <div className="download-manager-container">
      <h2 className="download-manager-title">Downloaded Courses</h2>

      <button className="action-buttons-row" onClick={loadDownloads} disabled={loading}>
        {loading ? 'Loading...' : 'Refresh'}
      </button>

      <div className="download-list">
        {downloads.length === 0 ? (
          <p className="no-downloads-message">No downloaded courses yet.</p>
        ) : (
          <div className="course-list">
            {downloads.map((course) => (
              <div
                key={course.id}
                className="course-card"
                style={{
                  backgroundColor: course.downloaded ? 'var(--bg-success)' : 'var(--bg-warning)',
                }}
              >
                <h3 className="course-card-title">{course.title}</h3>
                <p className="course-card-info-row"><strong className="course-card-label">Course ID:</strong> {course.course_id}</p>
                <p className="course-card-info-row"><strong className="course-card-label">Department:</strong> {course.department}</p>
                <p className="course-card-info-row"><strong className="course-card-label">Status:</strong> {course.downloaded ? '✓ Downloaded' : '⏳ Pending'}</p>
                {course.download_path && (
                  <p className="download-item-path">
                    <strong className="course-card-label">Location:</strong> {course.download_path}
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
