/**
 * Represents an MIT OpenCourseWare course with metadata and download status.
 *
 * The `has_videos` field uses a tri-state model:
 * - `undefined` or `null`: Video status unknown (not yet detected)
 * - `true`: Course has at least one video lecture
 * - `false`: Course has no videos (confirmed via detection)
 */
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
  /** Video availability status: undefined/null = unknown, true = has videos, false = no videos */
  has_videos?: boolean | null;
}
