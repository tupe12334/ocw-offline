use anyhow::Result;
use futures::StreamExt;
use std::path::Path;
use tokio::fs::File;
use tokio::io::AsyncWriteExt;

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
