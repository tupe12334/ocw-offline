export interface ApiCourse {
  course_id: string;
  title: string;
  department: string | string[];
  level: string | string[];
  url: string;
  description: string | null;
}
