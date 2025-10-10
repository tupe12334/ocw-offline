import { DownloadStatus } from './DownloadStatus';

export interface DownloadState {
  course_id: number;
  course_slug: string;
  status: DownloadStatus;

  total_files: number;
  completed_files: number;
  completed_file_paths: string[];

  current_file_url: string | null;
  current_file_path: string | null;
  current_file_bytes_downloaded: number;

  include_videos: boolean;
  total_videos: number;
  completed_videos: number;
  completed_video_ids: string[];

  paused_at: string | null;
  created_at: string;
  updated_at: string;
}
