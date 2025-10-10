import { OCWClient } from 'ocw-sdk';
import { ApiResponse } from './apiResponse';
import { ApiCoursesResponse } from './apiCoursesResponse';
import { ApiCourse } from './apiTypes';

export type ExtendedOCWClient = OCWClient & {
  listCourses: (params?: {
    audience?: string;
    offered_by?: string;
    offset?: number;
    limit?: number;
  }) => Promise<ApiResponse<ApiCoursesResponse>>;
  getCourseById: (id: number) => Promise<ApiResponse<ApiCourse>>;
};
