export interface SyncMetadata {
  id: number;
  last_sync_timestamp: string;
  sync_status: 'success' | 'failed' | 'in_progress';
  total_courses: number;
  error_message: string | null;
  created_at: string;
  updated_at: string;
}
