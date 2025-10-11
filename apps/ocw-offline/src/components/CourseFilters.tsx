interface CourseFilter {
  level: string;
  department: string;
  search: string;
  showOnlyDownloaded: boolean;
  showOnlyVideos: boolean;
}

interface CourseFiltersProps {
  filter: CourseFilter;
  setFilter: (filter: CourseFilter) => void;
}

export function CourseFilters({ filter, setFilter }: CourseFiltersProps) {
  return (
    <div className="search-filters-row">
      <input
        className="search-input"
        type="text"
        placeholder="Search courses..."
        value={filter.search}
        onChange={(e) => setFilter({ ...filter, search: e.target.value })}
      />
      <select
        className="filter-select"
        value={filter.level}
        onChange={(e) => setFilter({ ...filter, level: e.target.value })}
      >
        <option className="filter-select" value="">All Levels</option>
        <option className="filter-select" value="Undergraduate">Undergraduate</option>
        <option className="filter-select" value="Graduate">Graduate</option>
        <option className="filter-select" value="Non-Credit">Non-Credit</option>
      </select>
      <input
        className="filter-select"
        type="text"
        placeholder="Department..."
        value={filter.department}
        onChange={(e) => setFilter({ ...filter, department: e.target.value })}
      />
      <label className="action-buttons-row">
        <input
          className="action-buttons-row"
          type="checkbox"
          checked={filter.showOnlyDownloaded}
          onChange={(e) => setFilter({ ...filter, showOnlyDownloaded: e.target.checked })}
        />
        <span className="action-buttons-row">Show only downloaded</span>
      </label>
      <label className="action-buttons-row">
        <input
          className="action-buttons-row"
          type="checkbox"
          checked={filter.showOnlyVideos}
          onChange={(e) => setFilter({ ...filter, showOnlyVideos: e.target.checked })}
        />
        <span className="action-buttons-row">Show only courses with videos</span>
      </label>
    </div>
  );
}
