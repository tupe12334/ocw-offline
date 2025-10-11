import { VideoDownloadProgress } from '../types/VideoDownloadProgress';

interface VideoProgressIndicatorProps {
  progress: VideoDownloadProgress | null;
}

export function VideoProgressIndicator({ progress }: VideoProgressIndicatorProps) {
  return (
    <div className="download-progress-container">
      <p className="course-card-info-row"><strong className="course-card-label">📹 Downloading videos...</strong></p>
      {progress && (
        <p className="download-progress-status">
          Video {progress.current_video}/{progress.total_videos}: {progress.title}
          {progress.total_bytes && (
            <span className="download-progress-percentage"> - {progress.percentage.toFixed(1)}%</span>
          )}
        </p>
      )}
    </div>
  );
}
