import { CacheIndicator } from './CacheIndicator';
import { CourseBrowserToolbar } from './CourseBrowserToolbar';
import { CourseFilters } from './CourseFilters';
import { CourseBrowserList } from './CourseBrowserList';
import { useCacheStatus } from '../hooks/useCacheStatus';
import { useCourseData } from '../hooks/useCourseData';
import { useDownloadControls } from '../hooks/useDownloadControls';
import { useVideoDownload } from '../hooks/useVideoDownload';
import { useCourseFilters } from '../hooks/useCourseFilters';
import { useVideoDetection } from '../hooks/useVideoDetection';
import { useCourseBrowserInit } from '../hooks/useCourseBrowserInit';
import { formatTimeSince } from '../utils/formatTimeSince';

export function CourseBrowser() {
  const { refetch: refetchMetadata } = useCacheStatus();

  const {
    courses,
    loading,
    error,
    loadCachedCourses,
    checkAutoSync,
    handleManualRefresh,
  } = useCourseData(refetchMetadata);

  const {
    downloadStates,
    actionInProgress,
    loadDownloadStates,
    handlePause,
    handleResume,
    handleStop,
  } = useDownloadControls();

  const {
    includeVideos,
    setIncludeVideos,
    downloadingVideos,
    videoProgress,
    coursesWithNoVideos,
    handleDownload,
    handleDownloadVideos,
  } = useVideoDownload({ loadCachedCourses });

  const { filter, setFilter, filteredCourses } = useCourseFilters(courses);

  const { detectingVideos, detectVideosForAllCourses } = useVideoDetection(courses, loadCachedCourses);

  useCourseBrowserInit({ loadCachedCourses, checkAutoSync, loadDownloadStates });

  return (
    <div className="course-browser-container">
      <h2 className="course-browser-title">MIT OpenCourseWare - Course Browser</h2>

      <CacheIndicator />

      <CourseBrowserToolbar
        loading={loading}
        detectingVideos={detectingVideos}
        includeVideos={includeVideos}
        onRefresh={handleManualRefresh}
        onDetectVideos={detectVideosForAllCourses}
        onIncludeVideosChange={setIncludeVideos}
      />

      {error && (
        <div className="error-container">
          Error: {error}
        </div>
      )}

      <CourseFilters filter={filter} setFilter={setFilter} />

      <CourseBrowserList
        filteredCourses={filteredCourses}
        loading={loading}
        filter={filter}
        downloadStates={downloadStates}
        downloadingVideos={downloadingVideos}
        videoProgress={videoProgress}
        actionInProgress={actionInProgress}
        coursesWithNoVideos={coursesWithNoVideos}
        onPause={handlePause}
        onResume={handleResume}
        onStop={handleStop}
        onDownload={handleDownload}
        onDownloadVideos={handleDownloadVideos}
        formatTimeSince={formatTimeSince}
      />
    </div>
  );
}
