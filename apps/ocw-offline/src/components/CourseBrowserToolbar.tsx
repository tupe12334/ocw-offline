interface CourseBrowserToolbarProps {
  loading: boolean;
  detectingVideos: boolean;
  includeVideos: boolean;
  onRefresh: () => void;
  onDetectVideos: () => void;
  onIncludeVideosChange: (value: boolean) => void;
}

export function CourseBrowserToolbar({
  loading,
  detectingVideos,
  includeVideos,
  onRefresh,
  onDetectVideos,
  onIncludeVideosChange,
}: CourseBrowserToolbarProps) {
  return (
    <div className="action-buttons-row">
      <button className="action-buttons-row" onClick={onRefresh} disabled={loading}>
        {loading ? 'Refreshing...' : '🔄 Refresh Courses'}
      </button>

      <button className="action-buttons-row" onClick={onDetectVideos} disabled={loading || detectingVideos}>
        {detectingVideos ? 'Detecting Videos...' : '🎬 Detect Videos for All Courses'}
      </button>

      <label className="action-buttons-row">
        <input
          className="action-buttons-row"
          type="checkbox"
          checked={includeVideos}
          onChange={(e) => onIncludeVideosChange(e.target.checked)}
        />
        <span className="action-buttons-row">Include videos when downloading (uses rustube)</span>
      </label>
    </div>
  );
}
