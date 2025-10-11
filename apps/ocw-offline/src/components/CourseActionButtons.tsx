import { Course } from '../types/Course';
import { DownloadState } from '../types/DownloadState';
import { ActiveDownloadButtons } from './ActiveDownloadButtons';
import { PausedDownloadButtons } from './PausedDownloadButtons';
import { DownloadButtons } from './DownloadButtons';

interface CourseActionButtonsProps {
  course: Course;
  downloadState: DownloadState | undefined;
  isDownloadingVideos: boolean;
  isActionDisabled: boolean;
  coursesWithNoVideos: Set<number>;
  onPause: (courseId: number) => void;
  onResume: (courseId: number) => void;
  onStop: (courseId: number, deleteFiles: boolean) => void;
  onDownload: (courseUrl: string, courseId: string, dbId: number) => void;
  onDownloadVideos: (courseUrl: string, courseId: string, dbId: number) => void;
}

export function CourseActionButtons({
  course,
  downloadState,
  isDownloadingVideos,
  isActionDisabled,
  coursesWithNoVideos,
  onPause,
  onResume,
  onStop,
  onDownload,
  onDownloadVideos,
}: CourseActionButtonsProps) {
  return (
    <div className="course-card-actions">
      {downloadState && downloadState.status === 'active' && (
        <ActiveDownloadButtons
          courseId={course.id}
          isActionDisabled={isActionDisabled}
          onPause={onPause}
          onStop={onStop}
        />
      )}

      {downloadState && downloadState.status === 'paused' && (
        <PausedDownloadButtons
          courseId={course.id}
          isActionDisabled={isActionDisabled}
          onResume={onResume}
          onStop={onStop}
        />
      )}

      {(!downloadState || downloadState.status === 'completed' || downloadState.status === 'stopped' || downloadState.status === 'failed') && (
        <DownloadButtons
          course={course}
          isDownloadingVideos={isDownloadingVideos}
          coursesWithNoVideos={coursesWithNoVideos}
          onDownload={onDownload}
          onDownloadVideos={onDownloadVideos}
        />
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
  );
}
