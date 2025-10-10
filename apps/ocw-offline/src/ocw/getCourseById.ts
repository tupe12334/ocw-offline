import { CourseInfo } from '../types/CourseInfo';
import { OcwApiError } from '../errors/OcwApiError';
import { OcwGetCourseError } from '../errors/OcwGetCourseError';
import { createClient } from './createClient';
import { ApiCourse } from './apiTypes';

const client = createClient();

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

    return mapCourse(response.data);
  } catch (error) {
    console.error('Error getting course:', error);
    throw new OcwGetCourseError(`Failed to get course: ${error}`, error);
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
