import { useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { DownloadState } from '../types/DownloadState';

export function useDownloadControls() {
  const [downloadStates, setDownloadStates] = useState<Record<number, DownloadState>>({});
  const [actionInProgress, setActionInProgress] = useState<Record<number, boolean>>({});

  const loadDownloadStates = async () => {
    try {
      const states = await invoke<DownloadState[]>('get_download_states');
      const statesMap: Record<number, DownloadState> = {};
      states.forEach(state => {
        statesMap[state.course_id] = state;
      });
      setDownloadStates(statesMap);
    } catch (err) {
      console.error('Failed to load download states:', err);
    }
  };

  const handlePause = async (courseId: number) => {
    setActionInProgress(prev => ({ ...prev, [courseId]: true }));
    try {
      await invoke('pause_download', { courseId });
      await loadDownloadStates();
    } catch (err) {
      alert(`Failed to pause: ${String(err)}`);
    } finally {
      setActionInProgress(prev => ({ ...prev, [courseId]: false }));
    }
  };

  const handleResume = async (courseId: number) => {
    setActionInProgress(prev => ({ ...prev, [courseId]: true }));
    try {
      await invoke('resume_download', { courseId });
      await loadDownloadStates();
    } catch (err) {
      alert(`Failed to resume: ${String(err)}`);
    } finally {
      setActionInProgress(prev => ({ ...prev, [courseId]: false }));
    }
  };

  const handleStop = async (courseId: number, deleteFiles: boolean) => {
    const confirmMessage = deleteFiles
      ? 'Stop download and delete all partial files?'
      : 'Stop download but keep partial files for later?';

    if (!window.confirm(confirmMessage)) {
      return;
    }

    setActionInProgress(prev => ({ ...prev, [courseId]: true }));
    try {
      await invoke('stop_download', { courseId, deleteFiles });
      await loadDownloadStates();
    } catch (err) {
      alert(`Failed to stop: ${String(err)}`);
    } finally {
      setActionInProgress(prev => ({ ...prev, [courseId]: false }));
    }
  };

  return {
    downloadStates,
    actionInProgress,
    loadDownloadStates,
    handlePause,
    handleResume,
    handleStop,
  };
}
