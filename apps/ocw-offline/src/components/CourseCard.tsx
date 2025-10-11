import { Course } from '../types/Course';
import { DownloadState } from '../types/DownloadState';
import { VideoDownloadProgress } from '../types/VideoDownloadProgress';
import { DownloadStateIndicator } from './DownloadStateIndicator';
import { VideoProgressIndicator } from './VideoProgressIndicator';
import { CourseActionButtons } from './CourseActionButtons';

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

      {/* Video availability badges - tri-state display:
          - has_videos === true: Show "📹 Has Videos" (full opacity)
          - has_videos === false: Show "No videos" (60% opacity)
          - has_videos === null/undefined: Show "Video status unknown" (40% opacity)
      */}
      {course.has_videos === true && (
        <p className="course-card-info-row"><strong className="course-card-label">📹 Has Videos</strong></p>
      )}
      {course.has_videos === false && (
        <p className="course-card-info-row" style={{ opacity: 0.6 }}><strong className="course-card-label">No videos</strong></p>
      )}
      {(course.has_videos === null || course.has_videos === undefined) && (
        <p className="course-card-info-row" style={{ opacity: 0.4 }}><strong className="course-card-label">Video status unknown</strong></p>
      )}

      {/* Download state indicator */}
      {downloadState && (
        <DownloadStateIndicator
          downloadState={downloadState}
          formatTimeSince={formatTimeSince}
        />
      )}

      {/* Video download progress */}
      {isDownloadingVideos && (
        <VideoProgressIndicator progress={progress} />
      )}

      <CourseActionButtons
        course={course}
        downloadState={downloadState}
        isDownloadingVideos={isDownloadingVideos}
        isActionDisabled={isActionDisabled}
        coursesWithNoVideos={coursesWithNoVideos}
        onPause={onPause}
        onResume={onResume}
        onStop={onStop}
        onDownload={onDownload}
        onDownloadVideos={onDownloadVideos}
      />
    </div>
  );
}
