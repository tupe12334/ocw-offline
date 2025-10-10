import { OCWClient } from 'ocw-sdk';
import { CourseInfo } from './types';
import { OcwApiError } from './errors/OcwApiError';
import { OcwFetchError } from './errors/OcwFetchError';
import { OcwSearchError } from './errors/OcwSearchError';
import { OcwGetCourseError } from './errors/OcwGetCourseError';

interface ApiCourse {
  course_id: string;
  title: string;
  department: string | string[];
  level: string | string[];
  url: string;
  description: string | null;
}

interface ApiCoursesResponse {
  results: ApiCourse[];
  count: number;
}

interface ApiResponse<T> {
  data?: T;
  error?: unknown;
}

// Create OCWClient instance with type assertion for dynamic methods
const client = new OCWClient() as OCWClient & {
  listCourses: (params?: {
    audience?: string;
    offered_by?: string;
    offset?: number;
    limit?: number;
  }) => Promise<ApiResponse<ApiCoursesResponse>>;
  getCourseById: (id: number) => Promise<ApiResponse<ApiCourse>>;
};

/**
 * Fetch all OCW courses using ocw-sdk
 */
export async function fetchCourses(): Promise<CourseInfo[]> {
  const allCourses: CourseInfo[] = [];
  let offset = 0;
  const limit = 100;

  try {
    while (true) {
      console.log(`Fetching courses with offset: ${offset}`);

      const response = await client.listCourses({
        offered_by: 'OCW',
        offset,
        limit,
      });

      if (response.error) {
        throw new OcwApiError(`API error: ${JSON.stringify(response.error)}`, response.error);
      }

      if (!response.data || !response.data.results) {
        break;
      }

      // Map API response to CourseInfo
      for (const course of response.data.results) {
        allCourses.push({
          course_id: course.course_id || '',
          title: course.title || '',
          department: Array.isArray(course.department)
            ? course.department.join(', ')
            : String(course.department || ''),
          level: Array.isArray(course.level)
            ? course.level[0] || 'Unknown'
            : String(course.level || 'Unknown'),
          url: course.url || '',
          description: course.description || null,
        });
      }

      console.log(`Fetched ${response.data.results.length} courses (total: ${allCourses.length})`);

      // Break if we've fetched all courses
      if (response.data.count && allCourses.length >= response.data.count) {
        break;
      }

      // Also break if we received fewer results than requested
      if (response.data.results.length < limit) {
        break;
      }

      offset += limit;
    }

    console.log(`Successfully fetched ${allCourses.length} total courses`);
    return allCourses;
  } catch (error) {
    console.error('Error fetching courses:', error);
    throw new OcwFetchError(`Failed to fetch courses: ${error}`, error);
  }
}

/**
 * Search for courses with a query
 */
export async function searchCourses(query: string): Promise<CourseInfo[]> {
  try {
    // Note: ocw-sdk doesn't have a search method in the convenience API,
    // so we'll use the raw client to access the search endpoint
    const response = await client.raw.GET('/api/v0/courses/', {
      params: {
        query: {
          q: query,
          offered_by: 'OCW',
          limit: 100,
        },
      },
    }) as ApiResponse<ApiCoursesResponse>;

    if (response.error) {
      throw new OcwApiError(`API error: ${JSON.stringify(response.error)}`, response.error);
    }

    if (!response.data || !response.data.results) {
      return [];
    }

    return response.data.results.map((course: ApiCourse) => ({
      course_id: course.course_id || '',
      title: course.title || '',
      department: Array.isArray(course.department)
        ? course.department.join(', ')
        : String(course.department || ''),
      level: Array.isArray(course.level)
        ? course.level[0] || 'Unknown'
        : String(course.level || 'Unknown'),
      url: course.url || '',
      description: course.description || null,
    }));
  } catch (error) {
    console.error('Error searching courses:', error);
    throw new OcwSearchError(`Failed to search courses: ${error}`, error);
  }
}

/**
 * Get a course by ID
 */
export async function getCourseById(id: number): Promise<CourseInfo | null> {
  try {
    const response = await client.getCourseById(id);

    if (response.error) {
      if (response.error.toString().includes('404')) {
        return null;
      }
      throw new OcwApiError(`API error: ${JSON.stringify(response.error)}`, response.error);
    }

    if (!response.data) {
      return null;
    }

    const course = response.data;
    return {
      course_id: course.course_id || '',
      title: course.title || '',
      department: Array.isArray(course.department)
        ? course.department.join(', ')
        : String(course.department || ''),
      level: Array.isArray(course.level)
        ? course.level[0] || 'Unknown'
        : String(course.level || 'Unknown'),
      url: course.url || '',
      description: course.description || null,
    };
  } catch (error) {
    console.error('Error getting course:', error);
    throw new OcwGetCourseError(`Failed to get course: ${error}`, error);
  }
}
