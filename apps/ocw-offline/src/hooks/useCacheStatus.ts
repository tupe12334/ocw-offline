import { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { SyncMetadata } from '../types/SyncMetadata';
import { CacheStatus } from '../types/CacheStatus';

export function useCacheStatus() {
  const [status, setStatus] = useState<CacheStatus>({
    isStale: false,
    lastSyncDate: null,
    daysSinceSync: 0,
    freshnessLevel: 'fresh',
  });
  const [metadata, setMetadata] = useState<SyncMetadata | null>(null);

  const fetchMetadata = async () => {
    try {
      const meta = await invoke<SyncMetadata | null>('get_sync_metadata');
      setMetadata(meta);

      if (meta) {
        const lastSync = new Date(meta.last_sync_timestamp);
        const now = new Date();
        const daysDiff = Math.floor(
          (now.getTime() - lastSync.getTime()) / (1000 * 60 * 60 * 24)
        );

        let freshnessLevel: 'fresh' | 'stale' | 'very-stale' = 'fresh';
        if (daysDiff >= 14) {
          freshnessLevel = 'very-stale';
        } else if (daysDiff >= 7) {
          freshnessLevel = 'stale';
        }

        setStatus({
          isStale: daysDiff >= 7,
          lastSyncDate: lastSync,
          daysSinceSync: daysDiff,
          freshnessLevel,
        });
      }
    } catch (err) {
      console.error('Failed to fetch cache metadata:', err);
    }
  };

  useEffect(() => {
    fetchMetadata();
  }, []);

  return { status, metadata, refetch: fetchMetadata };
}
