import { useEffect } from 'react';

interface UseCourseBrowserInitParams {
  loadCachedCourses: () => Promise<void>;
  checkAutoSync: () => Promise<void>;
  loadDownloadStates: () => Promise<void>;
}

export function useCourseBrowserInit({
  loadCachedCourses,
  checkAutoSync,
  loadDownloadStates,
}: UseCourseBrowserInitParams) {
  useEffect(() => {
    loadCachedCourses();
    checkAutoSync();
    loadDownloadStates();

    const interval = setInterval(loadDownloadStates, 2000);
    return () => clearInterval(interval);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);
}
