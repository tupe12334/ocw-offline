import { useState, useEffect } from 'react';

export function useAppInitialization() {
  const [isInitialized, setIsInitialized] = useState(false);
  const [initError, setInitError] = useState<string | null>(null);

  useEffect(() => {
    async function initializeApp() {
      try {
        // Dynamically import Tauri API to ensure it's available
        const { invoke } = await import('@tauri-apps/api/core');
        await invoke('init_app');
        setIsInitialized(true);
      } catch (error) {
        console.error('Failed to initialize app:', error);
        setInitError(String(error));
      }
    }
    initializeApp();
  }, []);

  return { isInitialized, initError };
}
