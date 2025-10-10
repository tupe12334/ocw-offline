use anyhow::Result;
use futures::StreamExt;
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tokio::sync::mpsc;

use crate::video_scraper::VideoInfo;

#[derive(Debug, Clone, Serialize)]
pub struct VideoDownloadProgress {
    pub youtube_id: String,
    pub title: String,
    pub current_video: usize,
    pub total_videos: usize,
    pub downloaded_bytes: u64,
    pub total_bytes: Option<u64>,
    pub percentage: f64,
    pub status: VideoDownloadStatus,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", content = "data")]
pub enum VideoDownloadStatus {
    Queued,
    Downloading,
    Completed,
    Failed(String),
}

#[derive(Debug)]
pub struct VideoDownloadResult {
    pub youtube_id: String,
    pub success: bool,
    pub file_path: Option<PathBuf>,
    pub file_size: Option<u64>,
    pub error: Option<String>,
}

pub struct VideoDownloadManager {
    storage_path: PathBuf,
}

impl VideoDownloadManager {
    pub fn new(storage_path: PathBuf) -> Self {
        Self { storage_path }
    }

    /// Download single video with progress callback using rustube
    pub async fn download_video(
        &self,
        video_info: &VideoInfo,
        output_dir: &Path,
        progress_tx: mpsc::Sender<VideoDownloadProgress>,
        current_video: usize,
        total_videos: usize,
    ) -> Result<VideoDownloadResult> {
        // Sanitize filename
        let safe_title = sanitize_filename(&video_info.title);
        let filename = if let Some(num) = video_info.lecture_number {
            format!("{:02}-{}.mp4", num, safe_title)
        } else {
            format!("{}.mp4", safe_title)
        };

        let output_path = output_dir.join(&filename);

        // Check if file already exists
        if output_path.exists() {
            if let Ok(metadata) = tokio::fs::metadata(&output_path).await {
                return Ok(VideoDownloadResult {
                    youtube_id: video_info.youtube_id.clone(),
                    success: true,
                    file_path: Some(output_path),
                    file_size: Some(metadata.len()),
                    error: None,
                });
            }
        }

        // Retry logic with exponential backoff
        let max_retries = 3;
        let mut retry_count = 0;

        loop {
            match self.download_video_attempt(
                video_info,
                &output_path,
                progress_tx.clone(),
                current_video,
                total_videos,
            ).await {
                Ok(result) => return Ok(result),
                Err(e) => {
                    retry_count += 1;
                    if retry_count >= max_retries {
                        return Ok(VideoDownloadResult {
                            youtube_id: video_info.youtube_id.clone(),
                            success: false,
                            file_path: None,
                            file_size: None,
                            error: Some(format!("Failed after {} retries: {}", max_retries, e)),
                        });
                    }

                    // Exponential backoff: 1s, 2s, 4s
                    let backoff_secs = 2_u64.pow(retry_count - 1);
                    eprintln!("Retry {} for {}: waiting {}s...", retry_count, video_info.youtube_id, backoff_secs);
                    tokio::time::sleep(Duration::from_secs(backoff_secs)).await;
                }
            }
        }
    }

    async fn download_video_attempt(
        &self,
        video_info: &VideoInfo,
        output_path: &Path,
        progress_tx: mpsc::Sender<VideoDownloadProgress>,
        current_video: usize,
        total_videos: usize,
    ) -> Result<VideoDownloadResult> {
        // Send queued status
        progress_tx.send(VideoDownloadProgress {
            youtube_id: video_info.youtube_id.clone(),
            title: video_info.title.clone(),
            current_video,
            total_videos,
            downloaded_bytes: 0,
            total_bytes: None,
            percentage: 0.0,
            status: VideoDownloadStatus::Queued,
        }).await.ok();

        // 1. Fetch video metadata from YouTube using rustube
        let video = rustube::Video::from_id(&video_info.youtube_id).await
            .map_err(|e| anyhow::anyhow!("Failed to fetch video: {}", e))?;

        // 2. Select best quality MP4 stream (<= 1080p)
        let streams = video.streams().await
            .map_err(|e| anyhow::anyhow!("Failed to get streams: {}", e))?;

        let stream = streams
            .iter()
            .filter(|s| s.includes_video_track && s.mime.contains("mp4"))
            .filter(|s| s.height.unwrap_or(0) <= 1080)
            .max_by_key(|s| s.height.unwrap_or(0))
            .ok_or_else(|| anyhow::anyhow!("No suitable MP4 stream found (<= 1080p)"))?;

        // Send downloading status
        progress_tx.send(VideoDownloadProgress {
            youtube_id: video_info.youtube_id.clone(),
            title: video_info.title.clone(),
            current_video,
            total_videos,
            downloaded_bytes: 0,
            total_bytes: stream.content_length,
            percentage: 0.0,
            status: VideoDownloadStatus::Downloading,
        }).await.ok();

        // 3. Download content with timeout
        let content = tokio::select! {
            result = stream.download() => {
                result.map_err(|e| anyhow::anyhow!("Download failed: {}", e))?
            }
            _ = tokio::time::sleep(Duration::from_secs(1800)) => {
                anyhow::bail!("Download timeout (30 minutes)")
            }
        };

        let file_size = content.len() as u64;

        // 4. Save to file
        tokio::fs::write(&output_path, &content).await
            .map_err(|e| anyhow::anyhow!("Failed to write file: {}", e))?;

        // Send completed status
        progress_tx.send(VideoDownloadProgress {
            youtube_id: video_info.youtube_id.clone(),
            title: video_info.title.clone(),
            current_video,
            total_videos,
            downloaded_bytes: file_size,
            total_bytes: Some(file_size),
            percentage: 100.0,
            status: VideoDownloadStatus::Completed,
        }).await.ok();

        Ok(VideoDownloadResult {
            youtube_id: video_info.youtube_id.clone(),
            success: true,
            file_path: Some(output_path.to_path_buf()),
            file_size: Some(file_size),
            error: None,
        })
    }

    /// Download multiple videos with concurrency control
    pub async fn download_videos_batch(
        &self,
        videos: Vec<VideoInfo>,
        output_dir: &Path,
        max_concurrent: usize,
        progress_tx: mpsc::Sender<VideoDownloadProgress>,
    ) -> Result<Vec<VideoDownloadResult>> {
        let total_videos = videos.len();

        let tasks = videos.into_iter().enumerate().map(|(idx, video)| {
            let output_dir = output_dir.to_path_buf();
            let progress_tx = progress_tx.clone();
            let storage_path = self.storage_path.clone();

            async move {
                let manager = VideoDownloadManager::new(storage_path);
                manager.download_video(
                    &video,
                    &output_dir,
                    progress_tx,
                    idx + 1,
                    total_videos,
                ).await
            }
        });

        let results = futures::stream::iter(tasks)
            .buffer_unordered(max_concurrent)
            .collect::<Vec<_>>()
            .await;

        // Convert Result<Result<T>> to Result<T>
        let results: Result<Vec<_>> = results.into_iter().collect();
        results
    }
}

/// Sanitize filename to remove special characters
fn sanitize_filename(title: &str) -> String {
    title
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == ' ' || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect::<String>()
        .trim()
        .chars()
        .take(100) // Limit length
        .collect()
}

/// Validate YouTube video ID (11 characters, alphanumeric + _ -)
fn validate_youtube_id(id: &str) -> bool {
    id.len() == 11 && id.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sanitize_filename() {
        assert_eq!(
            sanitize_filename("Lecture 1: Introduction to Algorithms"),
            "Lecture 1_ Introduction to Algorithms"
        );

        assert_eq!(
            sanitize_filename("Video <with> special: chars/"),
            "Video _with_ special_ chars_"
        );

        assert_eq!(
            sanitize_filename("   Spaces   "),
            "Spaces"
        );
    }

    #[test]
    fn test_video_id_validation() {
        // Valid YouTube IDs (11 characters, alphanumeric + _ -)
        assert!(validate_youtube_id("dQw4w9WgXcQ"));
        assert!(validate_youtube_id("abc123XYZ_-"));

        // Invalid IDs
        assert!(!validate_youtube_id("short"));  // Too short
        assert!(!validate_youtube_id("toolongvideoid123"));  // Too long
        assert!(!validate_youtube_id("invalid@id!"));  // Invalid chars
        assert!(!validate_youtube_id(""));  // Empty
    }
}
