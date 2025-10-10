export interface CacheStatus {
  isStale: boolean;
  lastSyncDate: Date | null;
  daysSinceSync: number;
  freshnessLevel: 'fresh' | 'stale' | 'very-stale';
}
