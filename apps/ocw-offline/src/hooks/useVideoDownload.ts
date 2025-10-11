import { useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { VideoInfo } from '../types/VideoInfo';
import { VideoDownloadProgress } from '../types/VideoDownloadProgress';

interface UseVideoDownloadParams {
  loadCachedCourses: () => Promise<void>;
}

export function useVideoDownload({ loadCachedCourses }: UseVideoDownloadParams) {
  const [includeVideos, setIncludeVideos] = useState(false);
  const [downloadingVideos, setDownloadingVideos] = useState<Record<string, boolean>>({});
  const [videoProgress, setVideoProgress] = useState<Record<string, VideoDownloadProgress | null>>({});
  const [coursesWithNoVideos, setCoursesWithNoVideos] = useState<Set<number>>(new Set());

  const handleDownload = async (courseUrl: string, courseId: string, dbId: number) => {
    try {
      const result = await invoke<string>('download_course', { courseUrl });
      alert(result);
      await loadCachedCourses();

      if (includeVideos) {
        await handleDownloadVideos(courseUrl, courseId, dbId);
      }
    } catch (err) {
      alert(`Error: ${String(err)}`);
    }
  };

  const handleDownloadVideos = async (courseUrl: string, courseId: string, dbId: number) => {
    const courseSlug = courseUrl.split('/').filter(Boolean).pop() || courseId;

    try {
      setDownloadingVideos(prev => ({ ...prev, [courseId]: true }));

      const videos = await invoke<VideoInfo[]>('detect_course_videos', {
        courseUrl,
        courseId: dbId,
      });

      if (videos.length === 0) {
        alert('No videos found for this course');
        setDownloadingVideos(prev => ({ ...prev, [courseId]: false }));
        setCoursesWithNoVideos(prev => new Set(prev).add(dbId));
        return;
      }

      alert(`Found ${videos.length} videos. Starting download...`);

      const downloadResult = await invoke<string>('download_course_videos', {
        courseId: dbId,
        courseSlug,
      });

      alert(downloadResult);
    } catch (err) {
      alert(`Video download error: ${String(err)}`);
    } finally {
      setDownloadingVideos(prev => ({ ...prev, [courseId]: false }));
      setVideoProgress(prev => ({ ...prev, [courseId]: null }));
    }
  };

  return {
    includeVideos,
    setIncludeVideos,
    downloadingVideos,
    videoProgress,
    coursesWithNoVideos,
    handleDownload,
    handleDownloadVideos,
  };
}
