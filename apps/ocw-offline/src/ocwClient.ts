import { CourseInfo } from './types';

const API_BASE_URL = 'https://open.mit.edu/api/v0';

// Dynamic import of Tauri fetch to handle initialization
async function getHttpFetch() {
  try {
    const { fetch: tauriFetch } = await import('@tauri-apps/plugin-http');
    return tauriFetch;
  } catch (error) {
    console.error('Failed to load Tauri HTTP plugin, falling back to native fetch:', error);
    return fetch;
  }
}

/**
 * Fetch all OCW courses using Tauri's HTTP plugin
 */
export async function fetchCourses(): Promise<CourseInfo[]> {
  const allCourses: CourseInfo[] = [];
  let offset = 0;
  const limit = 100;

  try {
    const httpFetch = await getHttpFetch();

    while (true) {
      const url = `${API_BASE_URL}/courses/?offered_by=OCW&offset=${offset}&limit=${limit}`;

      const response = await httpFetch(url, {
        method: 'GET',
        headers: {
          'Content-Type': 'application/json',
        },
      });

      if (!response.ok) {
        throw new Error(`HTTP error! status: ${response.status}`);
      }

      const data = await response.json() as any;

      if (!data?.results) {
        break;
      }

      // Map API response to CourseInfo
      for (const course of data.results) {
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

      // Break if we've fetched all courses
      if (data.count && allCourses.length >= data.count) {
        break;
      }

      // Also break if we received fewer results than requested
      if (data.results.length < limit) {
        break;
      }

      offset += limit;
    }

    return allCourses;
  } catch (error) {
    console.error('Error fetching courses:', error);
    throw new Error(`Failed to fetch courses: ${error}`);
  }
}

/**
 * Search for courses with a query
 */
export async function searchCourses(query: string): Promise<CourseInfo[]> {
  try {
    const httpFetch = await getHttpFetch();
    const url = `${API_BASE_URL}/courses/?q=${encodeURIComponent(query)}&offered_by=OCW&limit=100`;

    const response = await httpFetch(url, {
      method: 'GET',
      headers: {
        'Content-Type': 'application/json',
      },
    });

    if (!response.ok) {
      throw new Error(`HTTP error! status: ${response.status}`);
    }

    const data = await response.json() as any;

    if (!data?.results) {
      return [];
    }

    return data.results.map((course: any) => ({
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
    throw new Error(`Failed to search courses: ${error}`);
  }
}

/**
 * Get a course by ID
 */
export async function getCourseById(id: string): Promise<CourseInfo | null> {
  try {
    const httpFetch = await getHttpFetch();
    const url = `${API_BASE_URL}/courses/${id}/`;

    const response = await httpFetch(url, {
      method: 'GET',
      headers: {
        'Content-Type': 'application/json',
      },
    });

    if (!response.ok) {
      if (response.status === 404) {
        return null;
      }
      throw new Error(`HTTP error! status: ${response.status}`);
    }

    const course = await response.json() as any;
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
    throw new Error(`Failed to get course: ${error}`);
  }
}
