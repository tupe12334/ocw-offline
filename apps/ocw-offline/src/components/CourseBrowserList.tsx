import { Course } from '../types/Course';
import { DownloadState } from '../types/DownloadState';
import { VideoDownloadProgress } from '../types/VideoDownloadProgress';
import { CourseCard } from './CourseCard';

interface CourseFilter {
  level: string;
  department: string;
  search: string;
  showOnlyDownloaded: boolean;
  showOnlyVideos: boolean;
}

interface CourseBrowserListProps {
  filteredCourses: Course[];
  loading: boolean;
  filter: CourseFilter;
  downloadStates: Record<number, DownloadState>;
  downloadingVideos: Record<string, boolean>;
  videoProgress: Record<string, VideoDownloadProgress | null>;
  actionInProgress: Record<number, boolean>;
  coursesWithNoVideos: Set<number>;
  onPause: (courseId: number) => void;
  onResume: (courseId: number) => void;
  onStop: (courseId: number, deleteFiles: boolean) => void;
  onDownload: (courseUrl: string, courseId: string, dbId: number) => void;
  onDownloadVideos: (courseUrl: string, courseId: string, dbId: number) => void;
  formatTimeSince: (timestamp: string | null) => string;
}

export function CourseBrowserList({
  filteredCourses,
  loading,
  filter,
  downloadStates,
  downloadingVideos,
  videoProgress,
  actionInProgress,
  coursesWithNoVideos,
  onPause,
  onResume,
  onStop,
  onDownload,
  onDownloadVideos,
  formatTimeSince,
}: CourseBrowserListProps) {
  return (
    <div className="course-list">
      {filteredCourses.length === 0 && !loading && (
        <p className="no-downloads-message">
          {filter.showOnlyDownloaded
            ? 'No downloaded courses found. Download some courses to see them here.'
            : 'No courses found. Click "Refresh Courses" to load from MIT OCW.'}
        </p>
      )}

      {filteredCourses.map((course) => (
        <CourseCard
          key={course.course_id}
          course={course}
          downloadState={downloadStates[course.id]}
          isDownloadingVideos={downloadingVideos[course.course_id]}
          progress={videoProgress[course.course_id]}
          isActionDisabled={actionInProgress[course.id]}
          coursesWithNoVideos={coursesWithNoVideos}
          onPause={onPause}
          onResume={onResume}
          onStop={onStop}
          onDownload={onDownload}
          onDownloadVideos={onDownloadVideos}
          formatTimeSince={formatTimeSince}
        />
      ))}
    </div>
  );
}
