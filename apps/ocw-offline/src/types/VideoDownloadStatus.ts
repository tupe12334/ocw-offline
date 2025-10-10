export type VideoDownloadStatus =
  | { type: 'Queued' }
  | { type: 'Downloading' }
  | { type: 'Completed' }
  | { type: 'Failed'; data: string };
