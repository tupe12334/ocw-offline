import { useCacheStatus } from '../hooks/useCacheStatus';

export function CacheIndicator() {
  const { status, metadata } = useCacheStatus();

  if (!metadata) {
    return (
      <div className="cache-no-data">
        No cached data. Click "Refresh Courses" to load courses.
      </div>
    );
  }

  const formatDate = () => {
    const rtf = new Intl.RelativeTimeFormat('en', { numeric: 'auto' });
    const daysDiff = status.daysSinceSync;

    if (daysDiff === 0) return 'today';
    if (daysDiff === 1) return 'yesterday';
    return rtf.format(-daysDiff, 'day');
  };

  return (
    <div
      className={`cache-status-container ${
        status.freshnessLevel === 'fresh' ? 'cache-status-fresh' :
        status.freshnessLevel === 'stale' ? 'cache-status-stale' :
        'cache-status-very-stale'
      }`}
    >
      <div className="cache-status-info">
        <strong className="course-card-label">Cache Status:</strong>{' '}
        {metadata.total_courses} courses •{' '}
        Last updated {status.lastSyncDate && formatDate()}
      </div>
      {metadata.sync_status === 'in_progress' && <span className="cache-status-info">⏳ Syncing...</span>}
      {metadata.sync_status === 'failed' && (
        <span className="cache-status-error">❌ Last sync failed</span>
      )}
    </div>
  );
}
