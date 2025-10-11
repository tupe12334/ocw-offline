import { Course } from '../types/Course';
import { DownloadState } from '../types/DownloadState';
import { VideoDownloadProgress } from '../types/VideoDownloadProgress';

interface CourseCardProps {
  course: Course;
  downloadState: DownloadState | undefined;
  isDownloadingVideos: boolean;
  progress: VideoDownloadProgress | null;
  isActionDisabled: boolean;
  coursesWithNoVideos: Set<number>;
  onPause: (courseId: number) => void;
  onResume: (courseId: number) => void;
  onStop: (courseId: number, deleteFiles: boolean) => void;
  onDownload: (courseUrl: string, courseId: string, dbId: number) => void;
  onDownloadVideos: (courseUrl: string, courseId: string, dbId: number) => void;
  formatTimeSince: (timestamp: string | null) => string;
}

export function CourseCard({
  course,
  downloadState,
  isDownloadingVideos,
  progress,
  isActionDisabled,
  coursesWithNoVideos,
  onPause,
  onResume,
  onStop,
  onDownload,
  onDownloadVideos,
  formatTimeSince,
}: CourseCardProps) {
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
              onClick={() => onPause(course.id)}
              disabled={isActionDisabled}
            >
              ⏸️ Pause
            </button>
            <button
              className="btn-stop"
              onClick={() => onStop(course.id, false)}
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
              onClick={() => onResume(course.id)}
              disabled={isActionDisabled}
            >
              ▶️ Resume
            </button>
            <button
              className="btn-stop-keep"
              onClick={() => onStop(course.id, false)}
              disabled={isActionDisabled}
            >
              ⏹️ Stop (Keep Files)
            </button>
            <button
              className="btn-stop-delete"
              onClick={() => onStop(course.id, true)}
              disabled={isActionDisabled}
            >
              🗑️ Stop & Delete
            </button>
          </>
        )}

        {/* Show download button if no active download state */}
        {(!downloadState || downloadState.status === 'completed' || downloadState.status === 'stopped' || downloadState.status === 'failed') && (
          <>
            <button
              className="action-buttons-row"
              onClick={() => onDownload(course.url, course.course_id, course.id)}
              disabled={isDownloadingVideos}
            >
              {isDownloadingVideos ? 'Downloading Videos...' : 'Download Course'}
            </button>

            {/* Only show video download button if we haven't confirmed this course has no videos */}
            {!coursesWithNoVideos.has(course.id) && (
              <button
                className="btn-download-videos"
                onClick={() => onDownloadVideos(course.url, course.course_id, course.id)}
                disabled={isDownloadingVideos}
                title="Download lecture videos for this course"
              >
                📹 Download Videos
              </button>
            )}
          </>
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
}
