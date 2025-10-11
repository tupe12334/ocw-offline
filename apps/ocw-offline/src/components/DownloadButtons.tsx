import { Course } from '../types/Course';

interface DownloadButtonsProps {
  course: Course;
  isDownloadingVideos: boolean;
  coursesWithNoVideos: Set<number>;
  onDownload: (courseUrl: string, courseId: string, dbId: number) => void;
  onDownloadVideos: (courseUrl: string, courseId: string, dbId: number) => void;
}

export function DownloadButtons({
  course,
  isDownloadingVideos,
  coursesWithNoVideos,
  onDownload,
  onDownloadVideos,
}: DownloadButtonsProps) {
  return (
    <>
      <button
        className="action-buttons-row"
        onClick={() => onDownload(course.url, course.course_id, course.id)}
        disabled={isDownloadingVideos}
      >
        {isDownloadingVideos ? 'Downloading Videos...' : 'Download Course'}
      </button>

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
  );
}
