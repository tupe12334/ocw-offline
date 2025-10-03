export interface Course {
  id: number;
  course_id: string;
  title: string;
  department: string;
  level: string;
  url: string;
  description: string | null;
  downloaded: boolean;
  download_path: string | null;
  created_at: string;
}

export interface CourseInfo {
  course_id: string;
  title: string;
  department: string;
  level: string;
  url: string;
  description: string | null;
}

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
