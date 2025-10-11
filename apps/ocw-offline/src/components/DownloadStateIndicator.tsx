import { DownloadState } from '../types/DownloadState';

interface DownloadStateIndicatorProps {
  downloadState: DownloadState;
  formatTimeSince: (timestamp: string | null) => string;
}

export function DownloadStateIndicator({ downloadState, formatTimeSince }: DownloadStateIndicatorProps) {
  return (
    <div className={`download-state-container ${
      downloadState.status === 'active' ? 'download-state-active' :
      downloadState.status === 'paused' ? 'download-state-paused' :
      downloadState.status === 'failed' ? 'download-state-failed' :
      ''
    }`}>
      <p className="course-card-info-row"><strong className="course-card-label">📦 Download Status: </strong>
        <span className={`download-status-text ${
          downloadState.status === 'active' ? 'download-status-active' :
          downloadState.status === 'paused' ? 'download-status-paused' :
          downloadState.status === 'failed' ? 'download-status-failed' :
          ''
        }`}>
          {downloadState.status}
        </span>
      </p>

      {downloadState.status === 'paused' && downloadState.paused_at && (
        <p className="download-paused-info">
          ⏸️ Paused {formatTimeSince(downloadState.paused_at)}
        </p>
      )}

      {(downloadState.status === 'active' || downloadState.status === 'paused') && (
        <div className="download-progress-info">
          <p className="course-card-info-row">
            📄 Files: {downloadState.completed_files}/{downloadState.total_files}
            {downloadState.total_files > 0 && (
              <span className="download-progress-percentage"> ({Math.round(downloadState.completed_files / downloadState.total_files * 100)}%)</span>
            )}
          </p>
          {downloadState.include_videos && (
            <p className="course-card-info-row">
              📹 Videos: {downloadState.completed_videos}/{downloadState.total_videos}
              {downloadState.total_videos > 0 && (
                <span className="download-progress-percentage"> ({Math.round(downloadState.completed_videos / downloadState.total_videos * 100)}%)</span>
              )}
            </p>
          )}
        </div>
      )}
    </div>
  );
}
