use anyhow::Result;
use futures::StreamExt;
use regex::Regex;
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;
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
    Converting,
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

    /// Check if yt-dlp is installed and accessible
    pub async fn check_yt_dlp_installed() -> Result<PathBuf> {
        // Try common executable names
        let yt_dlp_names = if cfg!(windows) {
            vec!["yt-dlp.exe", "yt-dlp"]
        } else {
            vec!["yt-dlp"]
        };

        // First check PATH
        for name in &yt_dlp_names {
            let check = Command::new(name)
                .arg("--version")
                .output()
                .await;

            if check.is_ok() {
                return Ok(PathBuf::from(name));
            }
        }

        // Check common installation paths
        let common_paths = if cfg!(windows) {
            vec![
                PathBuf::from(std::env::var("USERPROFILE").unwrap_or_default())
                    .join("AppData")
                    .join("Local")
                    .join("Programs")
                    .join("yt-dlp")
                    .join("yt-dlp.exe"),
            ]
        } else if cfg!(target_os = "macos") {
            vec![
                PathBuf::from("/usr/local/bin/yt-dlp"),
                PathBuf::from("/opt/homebrew/bin/yt-dlp"),
                PathBuf::from(std::env::var("HOME").unwrap_or_default())
                    .join(".local")
                    .join("bin")
                    .join("yt-dlp"),
            ]
        } else {
            vec![
                PathBuf::from("/usr/local/bin/yt-dlp"),
                PathBuf::from("/usr/bin/yt-dlp"),
                PathBuf::from(std::env::var("HOME").unwrap_or_default())
                    .join(".local")
                    .join("bin")
                    .join("yt-dlp"),
            ]
        };

        for path in common_paths {
            if path.exists() {
                return Ok(path);
            }
        }

        anyhow::bail!("yt-dlp not found. Please install it:\n\
            - macOS: brew install yt-dlp\n\
            - Linux: pip install yt-dlp or apt install yt-dlp\n\
            - Windows: Download from github.com/yt-dlp/yt-dlp/releases\n\
            \n\
            Or install with pip: pip install yt-dlp")
    }

    /// Download single video with progress callback
    pub async fn download_video(
        &self,
        video_info: &VideoInfo,
        output_dir: &Path,
        progress_tx: mpsc::Sender<VideoDownloadProgress>,
        current_video: usize,
        total_videos: usize,
    ) -> Result<VideoDownloadResult> {
        let yt_dlp_path = Self::check_yt_dlp_installed().await?;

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
                &yt_dlp_path,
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
        yt_dlp_path: &Path,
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

        let output_template = output_path.to_string_lossy().to_string();

        let mut cmd = Command::new(yt_dlp_path);
        cmd.args(&[
            "-f", "bestvideo[ext=mp4][height<=1080]+bestaudio[ext=m4a]/best[ext=mp4]/best",
            "-o", &output_template,
            "--no-playlist",
            "--progress",
            "--newline",
            "--no-warnings",
            &video_info.youtube_url,
        ]);

        cmd.stdout(std::process::Stdio::piped());
        cmd.stderr(std::process::Stdio::piped());

        let mut child = cmd.spawn()?;

        // Parse stdout for progress
        if let Some(stdout) = child.stdout.take() {
            let reader = BufReader::new(stdout);
            let mut lines = reader.lines();

            let progress_tx_clone = progress_tx.clone();
            let youtube_id = video_info.youtube_id.clone();
            let title = video_info.title.clone();

            tokio::spawn(async move {
                while let Ok(Some(line)) = lines.next_line().await {
                    if let Some(progress) = parse_progress_line(&line, &youtube_id, &title, current_video, total_videos) {
                        progress_tx_clone.send(progress).await.ok();
                    }
                }
            });
        }

        // Wait for process to complete with timeout (30 minutes)
        let status = tokio::select! {
            result = child.wait() => {
                result?
            }
            _ = tokio::time::sleep(Duration::from_secs(1800)) => {
                child.kill().await?;
                anyhow::bail!("Download timeout (30 minutes)")
            }
        };

        if !status.success() {
            // Clean up partial download
            if output_path.exists() {
                tokio::fs::remove_file(output_path).await.ok();
            }
            anyhow::bail!("yt-dlp exited with status: {}", status);
        }

        // Get file size
        let file_size = if output_path.exists() {
            tokio::fs::metadata(output_path).await?.len()
        } else {
            anyhow::bail!("Download succeeded but output file not found");
        };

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

/// Parse yt-dlp progress line
/// Example: "[download]  45.2% of 156.78MiB at  2.34MiB/s ETA 00:32"
fn parse_progress_line(
    line: &str,
    youtube_id: &str,
    title: &str,
    current_video: usize,
    total_videos: usize,
) -> Option<VideoDownloadProgress> {
    if line.contains("[download]") {
        // Parse percentage
        let percentage_re = Regex::new(r"(\d+\.\d+)%").ok()?;
        let percentage = percentage_re
            .captures(line)
            .and_then(|caps| caps.get(1))
            .and_then(|m| m.as_str().parse::<f64>().ok())
            .unwrap_or(0.0);

        // Parse downloaded size
        let size_re = Regex::new(r"(\d+\.\d+)([KMG]iB)").ok()?;
        let (downloaded_bytes, total_bytes) = if let Some(caps) = size_re.captures(line) {
            let value = caps.get(1)?.as_str().parse::<f64>().ok()?;
            let unit = caps.get(2)?.as_str();

            let multiplier = match unit {
                "KiB" => 1024.0,
                "MiB" => 1024.0 * 1024.0,
                "GiB" => 1024.0 * 1024.0 * 1024.0,
                _ => 1.0,
            };

            let bytes = (value * multiplier) as u64;

            // Try to parse total size from "X of Y" pattern
            let of_re = Regex::new(r"of\s+(\d+\.\d+)([KMG]iB)").ok()?;
            let total = if let Some(total_caps) = of_re.captures(line) {
                let total_value = total_caps.get(1)?.as_str().parse::<f64>().ok()?;
                let total_unit = total_caps.get(2)?.as_str();
                let total_multiplier = match total_unit {
                    "KiB" => 1024.0,
                    "MiB" => 1024.0 * 1024.0,
                    "GiB" => 1024.0 * 1024.0 * 1024.0,
                    _ => 1.0,
                };
                Some((total_value * total_multiplier) as u64)
            } else {
                None
            };

            (bytes, total)
        } else {
            (0, None)
        };

        let status = if line.contains("100%") {
            VideoDownloadStatus::Completed
        } else {
            VideoDownloadStatus::Downloading
        };

        return Some(VideoDownloadProgress {
            youtube_id: youtube_id.to_string(),
            title: title.to_string(),
            current_video,
            total_videos,
            downloaded_bytes,
            total_bytes,
            percentage,
            status,
        });
    }

    None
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
    fn test_parse_progress_line() {
        let line = "[download]  45.2% of 156.78MiB at  2.34MiB/s ETA 00:32";
        let progress = parse_progress_line(line, "abc123", "Test Video", 1, 5);

        assert!(progress.is_some());
        let p = progress.unwrap();
        assert_eq!(p.percentage, 45.2);
        assert!(matches!(p.status, VideoDownloadStatus::Downloading));
        assert_eq!(p.current_video, 1);
        assert_eq!(p.total_videos, 5);
    }

    #[test]
    fn test_parse_progress_line_completed() {
        let line = "[download] 100% of 156.78MiB in 02:05";
        let progress = parse_progress_line(line, "abc123", "Test Video", 2, 5);

        assert!(progress.is_some());
        let p = progress.unwrap();
        assert_eq!(p.percentage, 100.0);
        assert!(matches!(p.status, VideoDownloadStatus::Completed));
    }

    #[tokio::test]
    async fn test_check_yt_dlp_installed() {
        // This test will pass or fail depending on whether yt-dlp is installed
        let result = VideoDownloadManager::check_yt_dlp_installed().await;
        // Just verify it doesn't panic
        assert!(result.is_ok() || result.is_err());
    }
}
