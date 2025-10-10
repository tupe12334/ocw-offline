export interface CourseContent {
  id: number;
  course_id: number;
  content_type: string;
  title: string;
  url: string;
  file_path: string | null;
  downloaded: boolean;
  size_bytes: number | null;
}
