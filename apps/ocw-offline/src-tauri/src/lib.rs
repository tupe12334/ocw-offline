pub mod db;
mod downloader;
mod download_controller;
mod download_state;
pub mod video_scraper;
pub mod video_downloader;

use anyhow::Result;
use std::path::PathBuf;
use std::sync::Arc;
use tauri::State;
use tokio::sync::Mutex;

pub struct AppState {
    db_pool: Mutex<Option<sqlx::SqlitePool>>,
    storage_path: Mutex<PathBuf>,
    download_controller: Arc<Mutex<Option<download_controller::DownloadController>>>,
}

#[tauri::command]
async fn init_app(state: State<'_, AppState>) -> Result<String, String> {
    let storage_path = state.storage_path.lock().await.clone();
    let db_path = storage_path.join("ocw.db");

    tokio::fs::create_dir_all(&storage_path)
        .await
        .map_err(|e| e.to_string())?;

    let pool = db::init_db(db_path.to_str().unwrap())
        .await
        .map_err(|e| e.to_string())?;

    *state.db_pool.lock().await = Some(pool.clone());

    // Initialize download controller
    let controller = download_controller::DownloadController::new(pool, storage_path);
    *state.download_controller.lock().await = Some(controller);

    Ok("Database initialized successfully".to_string())
}

// Removed: fetch_courses - Frontend now uses ocw-sdk directly

#[tauri::command]
async fn get_all_courses(state: State<'_, AppState>) -> Result<Vec<db::Course>, String> {
    let pool_guard = state.db_pool.lock().await;
    let pool = pool_guard.as_ref().ok_or("Database not initialized")?;

    // Query courses from database
    let mut courses = db::get_all_courses(pool)
        .await
        .map_err(|e| e.to_string())?;

    // Get storage path
    let storage_path = state.storage_path.lock().await.clone();

    // Compute downloaded state from filesystem for each course
    for course in &mut courses {
        // Extract slug from URL (e.g., "https://ocw.mit.edu/courses/6-001/" -> "6-001")
        let slug = course.url
            .trim_end_matches('/')
            .split('/')
            .last()
            .unwrap_or("unknown");

        // Check filesystem for download state
        course.downloaded = download_state::is_course_downloaded_fs(&storage_path, slug);
    }

    Ok(courses)
}

#[tauri::command]
async fn download_course(
    state: State<'_, AppState>,
    course_url: String,
) -> Result<String, String> {
    let storage_path = state.storage_path.lock().await.clone();
    let courses_dir = storage_path.join("courses");
    std::fs::create_dir_all(&courses_dir).map_err(|e| e.to_string())?;

    // Get course slug from URL
    let slug = course_url
        .trim_end_matches('/')
        .split('/')
        .last()
        .unwrap_or("unknown");

    // Construct download URL
    let download_url = format!("https://ocw.mit.edu/courses/{}/{}.zip", slug, slug);

    // Download the ZIP file
    let destination = courses_dir.join(format!("{}.zip", slug));

    downloader::download_file(&download_url, &destination, None::<fn(downloader::DownloadProgress)>)
        .await
        .map_err(|e| format!("Download failed: {}", e))?;

    // Mark course as downloaded in database
    let pool_guard = state.db_pool.lock().await;
    if let Some(pool) = pool_guard.as_ref() {
        db::mark_course_downloaded(
            pool,
            &course_url,
            &destination.to_string_lossy()
        )
        .await
        .map_err(|e| format!("Failed to update database: {}", e))?;
    }

    Ok(format!("Course downloaded to: {}", destination.display()))
}

#[tauri::command]
async fn get_storage_path(state: State<'_, AppState>) -> Result<String, String> {
    let path = state.storage_path.lock().await.clone();
    Ok(path.to_string_lossy().to_string())
}

// NEW COMMANDS FOR COURSE CACHING

#[tauri::command]
async fn load_cached_courses(
    state: State<'_, AppState>
) -> Result<Vec<db::Course>, String> {
    let pool_guard = state.db_pool.lock().await;
    let pool = pool_guard
        .as_ref()
        .ok_or("Database not initialized")?;

    // Query courses from database
    let mut courses = db::get_all_courses(pool)
        .await
        .map_err(|e| e.to_string())?;

    // Get storage path
    let storage_path = state.storage_path.lock().await.clone();

    // Compute downloaded state from filesystem for each course
    for course in &mut courses {
        // Extract slug from URL
        let slug = course.url
            .trim_end_matches('/')
            .split('/')
            .last()
            .unwrap_or("unknown");

        // Check filesystem for download state
        course.downloaded = download_state::is_course_downloaded_fs(&storage_path, slug);
    }

    Ok(courses)
}

#[tauri::command]
async fn save_courses(
    state: State<'_, AppState>,
    courses: Vec<db::CourseInfo>,
) -> Result<String, String> {
    let pool_guard = state.db_pool.lock().await;
    let pool = pool_guard
        .as_ref()
        .ok_or("Database not initialized")?;

    // Start sync
    db::update_sync_metadata(pool, "in_progress", 0, None)
        .await
        .map_err(|e| e.to_string())?;

    // Upsert courses
    let count = db::upsert_courses(pool, &courses)
        .await
        .map_err(|e| {
            // Mark as failed
            let _ = futures::executor::block_on(
                db::update_sync_metadata(pool, "failed", 0, Some(&e.to_string()))
            );
            e.to_string()
        })?;

    // Mark as success
    db::update_sync_metadata(pool, "success", count as i64, None)
        .await
        .map_err(|e| e.to_string())?;

    Ok(format!("Saved {} courses to database", count))
}

#[tauri::command]
async fn get_sync_metadata(
    state: State<'_, AppState>
) -> Result<Option<db::SyncMetadata>, String> {
    let pool_guard = state.db_pool.lock().await;
    let pool = pool_guard
        .as_ref()
        .ok_or("Database not initialized")?;

    let metadata = db::get_sync_metadata(pool)
        .await
        .map_err(|e| e.to_string())?;

    Ok(metadata)
}

#[tauri::command]
async fn check_and_auto_sync(
    state: State<'_, AppState>,
) -> Result<serde_json::Value, String> {
    let pool_guard = state.db_pool.lock().await;
    let pool = pool_guard
        .as_ref()
        .ok_or("Database not initialized")?;

    let metadata = db::get_sync_metadata(pool)
        .await
        .map_err(|e| e.to_string())?;

    let should_sync = match metadata {
        None => true,  // Never synced
        Some(ref meta) => {
            // Check if last sync > 7 days ago
            let last_sync = chrono::DateTime::parse_from_rfc3339(&meta.last_sync_timestamp)
                .map_err(|e| e.to_string())?;
            let now = chrono::Utc::now();
            let duration = now.signed_duration_since(last_sync);

            duration.num_days() >= 7
        }
    };

    // Return status to frontend - frontend handles actual fetching
    Ok(serde_json::json!({
        "should_sync": should_sync,
        "metadata": metadata
    }))
}

// Removed: manual_sync_courses - Frontend handles fetching via ocw-sdk, then calls save_courses

// VIDEO DOWNLOAD COMMANDS

/// Detect videos in a course and save metadata to database
#[tauri::command]
async fn detect_course_videos(
    state: State<'_, AppState>,
    course_url: String,
    course_id: i64,
) -> Result<Vec<video_scraper::VideoInfo>, String> {
    // Check if course has video gallery
    let has_videos = video_scraper::has_video_gallery(&course_url)
        .await
        .map_err(|e| e.to_string())?;

    if !has_videos {
        return Ok(vec![]);
    }

    // Extract video metadata
    let videos = video_scraper::extract_course_videos(&course_url)
        .await
        .map_err(|e| e.to_string())?;

    // Save to database
    let pool_guard = state.db_pool.lock().await;
    let pool = pool_guard.as_ref().ok_or("Database not initialized")?;

    db::insert_videos(pool, course_id, &videos)
        .await
        .map_err(|e| e.to_string())?;

    Ok(videos)
}

/// Download videos for a course with progress tracking
#[tauri::command]
async fn download_course_videos(
    state: State<'_, AppState>,
    course_id: i64,
    course_slug: String,
) -> Result<String, String> {
    let storage_path = state.storage_path.lock().await.clone();
    let video_dir = storage_path.join("courses").join(&course_slug).join("videos");

    tokio::fs::create_dir_all(&video_dir)
        .await
        .map_err(|e| e.to_string())?;

    // Get videos from database
    let pool_guard = state.db_pool.lock().await;
    let pool = pool_guard.as_ref().ok_or("Database not initialized")?;

    let course_videos = db::get_course_videos(pool, course_id)
        .await
        .map_err(|e| e.to_string())?;

    if course_videos.is_empty() {
        return Ok("No videos found for this course".to_string());
    }

    // Convert to VideoInfo
    let videos: Vec<video_scraper::VideoInfo> = course_videos
        .iter()
        .filter_map(|cv| {
            // Parse YouTube ID from URL
            let youtube_id = cv.url.split("v=").nth(1)?.split('&').next()?;
            Some(video_scraper::VideoInfo {
                youtube_id: youtube_id.to_string(),
                title: cv.title.clone(),
                youtube_url: cv.url.clone(),
                lecture_number: None, // Parse from title if needed
            })
        })
        .collect();

    // Download videos
    let manager = video_downloader::VideoDownloadManager::new(storage_path);
    let (progress_tx, mut progress_rx) = tokio::sync::mpsc::channel::<video_downloader::VideoDownloadProgress>(100);

    // Spawn progress listener (logs to console for now)
    tokio::spawn(async move {
        while let Some(progress) = progress_rx.recv().await {
            eprintln!(
                "Video {}/{}: {:.1}% - {}",
                progress.current_video,
                progress.total_videos,
                progress.percentage,
                progress.title
            );
        }
    });

    let results = manager
        .download_videos_batch(videos, &video_dir, 2, progress_tx)
        .await
        .map_err(|e| e.to_string())?;

    // Update database with results
    for result in &results {
        if result.success {
            if let (Some(ref path), Some(size)) = (&result.file_path, result.file_size) {
                db::update_video_download_status(
                    pool,
                    course_id,
                    &result.youtube_id,
                    path,
                    size,
                )
                .await
                .map_err(|e| e.to_string())?;
            }
        } else if let Some(ref error) = result.error {
            db::mark_video_failed(pool, course_id, &result.youtube_id, error)
                .await
                .ok(); // Don't fail entire operation
        }
    }

    let success_count = results.iter().filter(|r| r.success).count();
    let failed_count = results.len() - success_count;

    Ok(format!(
        "Downloaded {} of {} videos ({} failed)",
        success_count,
        results.len(),
        failed_count
    ))
}

/// Get video download status for a course
#[tauri::command]
async fn get_course_videos(
    state: State<'_, AppState>,
    course_id: i64,
) -> Result<Vec<db::CourseContent>, String> {
    let pool_guard = state.db_pool.lock().await;
    let pool = pool_guard.as_ref().ok_or("Database not initialized")?;

    let mut videos = db::get_course_videos(pool, course_id)
        .await
        .map_err(|e| e.to_string())?;

    // Compute downloaded state from filesystem for each video
    for video in &mut videos {
        if let Some(ref file_path) = video.file_path {
            // Video has a file_path - check if file exists on filesystem
            video.downloaded = download_state::is_video_downloaded_fs(std::path::Path::new(file_path));
        } else {
            // No file_path means video is not downloaded
            video.downloaded = false;
        }
    }

    Ok(videos)
}

// DOWNLOAD CONTROL COMMANDS

/// Pause an active download
#[tauri::command]
async fn pause_download(
    state: State<'_, AppState>,
    course_id: i64,
) -> Result<String, String> {
    let controller_guard = state.download_controller.lock().await;
    let controller = controller_guard
        .as_ref()
        .ok_or("Download controller not initialized")?;

    controller
        .pause_download(course_id)
        .await
        .map_err(|e| e.to_string())?;

    Ok("Download paused successfully".to_string())
}

/// Resume a paused download
#[tauri::command]
async fn resume_download(
    state: State<'_, AppState>,
    course_id: i64,
) -> Result<String, String> {
    let controller_guard = state.download_controller.lock().await;
    let controller = controller_guard
        .as_ref()
        .ok_or("Download controller not initialized")?;

    controller
        .resume_download(course_id)
        .await
        .map_err(|e| e.to_string())?;

    Ok("Download resumed successfully".to_string())
}

/// Stop a download permanently
#[tauri::command]
async fn stop_download(
    state: State<'_, AppState>,
    course_id: i64,
    delete_files: bool,
) -> Result<String, String> {
    let controller_guard = state.download_controller.lock().await;
    let controller = controller_guard
        .as_ref()
        .ok_or("Download controller not initialized")?;

    controller
        .stop_download(course_id, delete_files)
        .await
        .map_err(|e| e.to_string())?;

    Ok("Download stopped successfully".to_string())
}

/// Get all download states
#[tauri::command]
async fn get_download_states(
    state: State<'_, AppState>,
) -> Result<Vec<download_state::DownloadState>, String> {
    let controller_guard = state.download_controller.lock().await;
    let controller = controller_guard
        .as_ref()
        .ok_or("Download controller not initialized")?;

    let states = controller
        .get_all_download_states()
        .await
        .map_err(|e| e.to_string())?;

    Ok(states)
}


#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    let storage_path = PathBuf::from(home).join(".ocw-offline");

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_http::init())
        .manage(AppState {
            db_pool: Mutex::new(None),
            storage_path: Mutex::new(storage_path),
            download_controller: Arc::new(Mutex::new(None)),
        })
        .invoke_handler(tauri::generate_handler![
            init_app,
            get_all_courses,
            download_course,
            get_storage_path,
            load_cached_courses,
            save_courses,
            get_sync_metadata,
            check_and_auto_sync,
            detect_course_videos,
            download_course_videos,
            get_course_videos,
            pause_download,
            resume_download,
            stop_download,
            get_download_states,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
