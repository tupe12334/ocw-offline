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

export interface SyncMetadata {
  id: number;
  last_sync_timestamp: string;
  sync_status: 'success' | 'failed' | 'in_progress';
  total_courses: number;
  error_message: string | null;
  created_at: string;
  updated_at: string;
}

export interface CacheStatus {
  isStale: boolean;
  lastSyncDate: Date | null;
  daysSinceSync: number;
  freshnessLevel: 'fresh' | 'stale' | 'very-stale';
}

// Video Download Types

export interface VideoInfo {
  youtube_id: string;
  title: string;
  youtube_url: string;
  lecture_number: number | null;
}

export interface VideoDownloadProgress {
  youtube_id: string;
  title: string;
  current_video: number;
  total_videos: number;
  downloaded_bytes: number;
  total_bytes: number | null;
  percentage: number;
  status: VideoDownloadStatus;
}

export type VideoDownloadStatus =
  | { type: 'Queued' }
  | { type: 'Downloading' }
  | { type: 'Completed' }
  | { type: 'Failed'; data: string };

// Download Control Types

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

export type DownloadStatus =
  | 'queued'
  | 'active'
  | 'paused'
  | 'stopped'
  | 'completed'
  | 'failed';
