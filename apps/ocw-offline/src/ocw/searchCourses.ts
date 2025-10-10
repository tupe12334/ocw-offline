import { CourseInfo } from '../types/CourseInfo';
import { OcwApiError } from '../errors/OcwApiError';
import { OcwSearchError } from '../errors/OcwSearchError';
import { createClient } from './createClient';
import { validateApiResponse } from './validateApiResponse';
import { ApiCoursesResponse } from './apiCoursesResponse';
import { ApiCourse } from './apiTypes';

const client = createClient();

export async function searchCourses(query: string): Promise<CourseInfo[]> {
  try {
    // Note: ocw-sdk doesn't have a search method in the convenience API,
    // so we'll use the raw client to access the search endpoint
    const rawResponse = await client.raw.GET('/api/v0/courses/', {
      params: {
        query: {
          q: query,
          offered_by: 'OCW',
          limit: 100,
        },
      },
    });
    const response = validateApiResponse<ApiCoursesResponse>(rawResponse);

    if (response.error) {
      throw new OcwApiError(`API error: ${JSON.stringify(response.error)}`, response.error);
    }

    if (!response.data || !response.data.results) {
      return [];
    }

    return response.data.results.map((course: ApiCourse) => mapCourse(course));
  } catch (error) {
    console.error('Error searching courses:', error);
    throw new OcwSearchError(`Failed to search courses: ${error}`, error);
  }
}

function mapCourse(course: ApiCourse): CourseInfo {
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
}
