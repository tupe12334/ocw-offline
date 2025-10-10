import { useCacheStatus } from '../hooks/useCacheStatus';

export function CacheIndicator() {
  const { status, metadata } = useCacheStatus();

  if (!metadata) {
    return (
      <div style={{ padding: '10px', backgroundColor: 'var(--bg-secondary)' }}>
        No cached data. Click "Refresh Courses" to load courses.
      </div>
    );
  }

  const freshnessColors = {
    fresh: '#4ade80',
    stale: '#fbbf24',
    'very-stale': '#ef4444',
  };

  const formatDate = () => {
    const rtf = new Intl.RelativeTimeFormat('en', { numeric: 'auto' });
    const daysDiff = status.daysSinceSync;

    if (daysDiff === 0) return 'today';
    if (daysDiff === 1) return 'yesterday';
    return rtf.format(-daysDiff, 'day');
  };

  return (
    <div
      style={{
        padding: '10px',
        backgroundColor: 'var(--bg-secondary)',
        borderLeft: `4px solid ${freshnessColors[status.freshnessLevel]}`,
        display: 'flex',
        justifyContent: 'space-between',
        alignItems: 'center',
      }}
    >
      <div>
        <strong>Cache Status:</strong>{' '}
        {metadata.total_courses} courses •{' '}
        Last updated {status.lastSyncDate && formatDate()}
      </div>
      {metadata.sync_status === 'in_progress' && <span>⏳ Syncing...</span>}
      {metadata.sync_status === 'failed' && (
        <span style={{ color: '#ef4444' }}>❌ Last sync failed</span>
      )}
    </div>
  );
}
