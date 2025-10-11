import { useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { Course } from '../types/Course';
import { fetchCourses as fetchCoursesFromSDK } from '../ocw/fetchCourses';

export function useCourseData(refetchMetadata: () => void) {
  const [courses, setCourses] = useState<Course[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const loadCachedCourses = async () => {
    try {
      const cachedCourses = await invoke<Course[]>('load_cached_courses');
      setCourses(cachedCourses);
    } catch (err) {
      console.error('Failed to load cached courses:', err);
    }
  };

  const checkAutoSync = async () => {
    try {
      const result = await invoke<{ should_sync: boolean, metadata: unknown }>('check_and_auto_sync');

      if (result.should_sync) {
        setTimeout(() => handleManualRefresh(), 100);
      }
    } catch (err) {
      console.error('Auto-sync check failed:', err);
    }
  };

  const handleManualRefresh = async () => {
    setLoading(true);
    setError(null);

    try {
      const fetchedCourses = await fetchCoursesFromSDK();
      await invoke('save_courses', { courses: fetchedCourses });
      await loadCachedCourses();
      refetchMetadata();
      alert(`Successfully synced ${fetchedCourses.length} courses`);
    } catch (err) {
      setError(String(err));
      console.error('Manual refresh failed:', err);
    } finally {
      setLoading(false);
    }
  };

  return {
    courses,
    loading,
    error,
    loadCachedCourses,
    checkAutoSync,
    handleManualRefresh,
  };
}
