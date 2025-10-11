import { useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { Course } from '../types/Course';

/**
 * Manages background video detection for all courses with unknown video status.
 *
 * This hook provides functionality to batch-detect video availability for courses
 * where `has_videos` is null or undefined. It implements rate limiting (500ms between
 * requests) to respect server resources and provides progress feedback via alerts.
 *
 * @param courses - Array of all courses
 * @param loadCachedCourses - Function to reload courses after detection completes
 * @returns Detection state and trigger function
 */
export function useVideoDetection(courses: Course[], loadCachedCourses: () => Promise<void>) {
  const [detectingVideos, setDetectingVideos] = useState(false);

  /**
   * Detects video availability for all courses with unknown status.
   *
   * This function:
   * 1. Filters courses where has_videos is null/undefined
   * 2. For each course, calls detect_course_videos to check for videos
   * 3. Updates the database with has_videos = true/false based on detection
   * 4. Implements 500ms rate limiting between requests
   * 5. Handles errors gracefully without stopping the batch
   * 6. Reloads courses and displays summary when complete
   *
   * @returns Promise that resolves when all detection is complete
   */
  const detectVideosForAllCourses = async () => {
    setDetectingVideos(true);

    // Filter courses with unknown video status (null or undefined)
    const coursesToDetect = courses.filter(
      course => course.has_videos === null || course.has_videos === undefined
    );

    if (coursesToDetect.length === 0) {
      alert('All courses already have video status detected');
      setDetectingVideos(false);
      return;
    }

    let detected = 0;
    let failed = 0;

    for (const course of coursesToDetect) {
      try {
        // Detect videos for this course
        const videos = await invoke<unknown[]>('detect_course_videos', {
          courseUrl: course.url,
          courseId: course.id,
        });

        // Update database: true if videos found, false otherwise
        const hasVideos = videos.length > 0;
        await invoke('update_course_has_videos', {
          courseId: course.id,
          hasVideos,
        });

        detected++;
      } catch (err) {
        console.error(`Failed to detect videos for ${course.course_id}:`, err);
        failed++;
      }

      // Rate limiting: 500ms delay between requests to respect server resources
      await new Promise(resolve => setTimeout(resolve, 500));
    }

    await loadCachedCourses();
    alert(`Video detection complete!\nDetected: ${detected}\nFailed: ${failed}`);
    setDetectingVideos(false);
  };

  return {
    detectingVideos,
    detectVideosForAllCourses,
  };
}
