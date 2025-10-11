import { useState, useMemo } from 'react';
import { Course } from '../types/Course';

/**
 * Filter options for course browsing.
 *
 * The `showOnlyVideos` filter uses strict equality to only include courses
 * where `has_videos === true`, excluding both courses without videos (false)
 * and courses with unknown video status (null/undefined).
 */
interface CourseFilter {
  level: string;
  department: string;
  search: string;
  showOnlyDownloaded: boolean;
  /** When true, only show courses with confirmed video content */
  showOnlyVideos: boolean;
}

/**
 * Manages course filtering state and logic for the course browser.
 *
 * Supports filtering by:
 * - Level (Undergraduate, Graduate, Non-Credit)
 * - Department (partial text match)
 * - Search (title or course ID)
 * - Downloaded status (only show downloaded courses)
 * - Video availability (only show courses with videos)
 *
 * @param courses - Array of courses to filter
 * @returns Filter state, setter, and filtered courses array
 */
export function useCourseFilters(courses: Course[]) {
  const [filter, setFilter] = useState<CourseFilter>({
    level: '',
    department: '',
    search: '',
    showOnlyDownloaded: false,
    showOnlyVideos: false,
  });

  const filteredCourses = useMemo(() => {
    return courses.filter(course => {
      const matchesLevel = !filter.level || course.level === filter.level;
      const matchesDept = !filter.department || course.department.includes(filter.department);
      const matchesSearch = !filter.search ||
        course.title.toLowerCase().includes(filter.search.toLowerCase()) ||
        course.course_id.toLowerCase().includes(filter.search.toLowerCase());
      const matchesDownloaded = !filter.showOnlyDownloaded || course.downloaded;
      // Video filter uses strict equality to exclude both false and null/undefined
      // Only courses with has_videos === true will pass this filter
      const matchesVideos = !filter.showOnlyVideos || course.has_videos === true;
      return matchesLevel && matchesDept && matchesSearch && matchesDownloaded && matchesVideos;
    });
  }, [courses, filter]);

  return {
    filter,
    setFilter,
    filteredCourses,
  };
}
