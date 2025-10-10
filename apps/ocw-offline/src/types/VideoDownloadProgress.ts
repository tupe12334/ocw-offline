import { VideoDownloadStatus } from './VideoDownloadStatus';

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
