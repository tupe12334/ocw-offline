import { CourseInfo } from '../types/CourseInfo';
import { OcwApiError } from '../errors/OcwApiError';
import { OcwFetchError } from '../errors/OcwFetchError';
import { createClient } from './createClient';
import { ApiCourse } from './apiTypes';

const client = createClient();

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
        allCourses.push(mapCourse(course));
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
