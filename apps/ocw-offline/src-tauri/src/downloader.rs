use anyhow::Result;
use futures::StreamExt;
use std::path::Path;
use tokio::fs::{File, OpenOptions};
use tokio::io::AsyncWriteExt;
use tokio_util::sync::CancellationToken;

#[derive(Debug, Clone, serde::Serialize)]
pub struct DownloadProgress {
    pub url: String,
    pub downloaded_bytes: u64,
    pub total_bytes: Option<u64>,
    pub percentage: f64,
}

/// Download a file from a URL and save it to disk
pub async fn download_file(
    url: &str,
    destination: &Path,
    progress_callback: Option<impl Fn(DownloadProgress)>,
) -> Result<()> {
    let client = reqwest::Client::new();
    let response = client.get(url).send().await?;

    let total_size = response.content_length();

    // Create parent directory if it doesn't exist
    if let Some(parent) = destination.parent() {
        tokio::fs::create_dir_all(parent).await?;
    }

    let mut file = File::create(destination).await?;
    let mut stream = response.bytes_stream();
    let mut downloaded: u64 = 0;

    while let Some(chunk) = stream.next().await {
        let chunk = chunk?;
        file.write_all(&chunk).await?;

        downloaded += chunk.len() as u64;

        if let Some(ref callback) = progress_callback {
            let percentage = if let Some(total) = total_size {
                (downloaded as f64 / total as f64) * 100.0
            } else {
                0.0
            };

            callback(DownloadProgress {
                url: url.to_string(),
                downloaded_bytes: downloaded,
                total_bytes: total_size,
                percentage,
            });
        }
    }

    file.flush().await?;
    Ok(())
}

/// Download multiple files concurrently
pub async fn download_batch(
    urls: Vec<(String, String)>, // (url, destination_path)
    max_concurrent: usize,
) -> Result<Vec<Result<()>>> {
    let tasks = urls.into_iter().map(|(url, dest)| {
        tokio::spawn(async move {
            download_file(&url, Path::new(&dest), None::<fn(DownloadProgress)>).await
        })
    });

    let results = futures::stream::iter(tasks)
        .buffer_unordered(max_concurrent)
        .collect::<Vec<_>>()
        .await;

    Ok(results.into_iter().map(|r| r.unwrap()).collect())
}

/// Download a file with resume support and cancellation
pub async fn download_file_resumable(
    url: &str,
    destination: &Path,
    cancel_token: CancellationToken,
    progress_callback: Option<impl Fn(DownloadProgress)>,
) -> Result<()> {
    // Check if file exists and get its size for resume
    let resume_from = if destination.exists() {
        tokio::fs::metadata(destination).await?.len()
    } else {
        0
    };

    let client = reqwest::Client::new();
    let mut request = client.get(url);

    // Add Range header if resuming
    if resume_from > 0 {
        request = request.header("Range", format!("bytes={}-", resume_from));
    }

    let response = request.send().await?;

    // Check if server supports resume (206 Partial Content)
    let supports_resume = response.status() == reqwest::StatusCode::PARTIAL_CONTENT;
    let total_size = response.content_length();

    // Calculate actual total size (including already downloaded bytes)
    let complete_size = if supports_resume && resume_from > 0 {
        total_size.map(|s| s + resume_from)
    } else {
        total_size
    };

    // Create parent directory if it doesn't exist
    if let Some(parent) = destination.parent() {
        tokio::fs::create_dir_all(parent).await?;
    }

    // Open file in append mode if resuming, create new otherwise
    let mut file = if supports_resume && resume_from > 0 {
        OpenOptions::new()
            .append(true)
            .open(destination)
            .await?
    } else {
        File::create(destination).await?
    };

    let mut stream = response.bytes_stream();
    let mut downloaded = resume_from;

    while let Some(chunk_result) = stream.next().await {
        // Check for cancellation
        if cancel_token.is_cancelled() {
            return Err(anyhow::anyhow!("Download cancelled"));
        }

        let chunk = chunk_result?;
        file.write_all(&chunk).await?;

        downloaded += chunk.len() as u64;

        if let Some(ref callback) = progress_callback {
            let percentage = if let Some(total) = complete_size {
                (downloaded as f64 / total as f64) * 100.0
            } else {
                0.0
            };

            callback(DownloadProgress {
                url: url.to_string(),
                downloaded_bytes: downloaded,
                total_bytes: complete_size,
                percentage,
            });
        }
    }

    file.flush().await?;
    Ok(())
}

/// Download multiple files concurrently with cancellation support
pub async fn download_batch_cancellable(
    urls: Vec<(String, String)>, // (url, destination_path)
    max_concurrent: usize,
    cancel_token: CancellationToken,
) -> Result<Vec<Result<()>>> {
    let tasks = urls.into_iter().map(|(url, dest)| {
        let token = cancel_token.clone();
        tokio::spawn(async move {
            // Check cancellation before starting each download
            if token.is_cancelled() {
                return Err(anyhow::anyhow!("Download cancelled"));
            }
            download_file_resumable(&url, Path::new(&dest), token, None::<fn(DownloadProgress)>).await
        })
    });

    let results = futures::stream::iter(tasks)
        .buffer_unordered(max_concurrent)
        .collect::<Vec<_>>()
        .await;

    Ok(results.into_iter().map(|r| r.unwrap()).collect())
}
