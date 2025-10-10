import { ApiCourse } from './apiTypes';

export interface ApiCoursesResponse {
  results: ApiCourse[];
  count: number;
}
