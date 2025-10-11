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

    // Download complete - filesystem now reflects download state
    // No need to update database `downloaded` field (deprecated approach)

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

    // Videos downloaded - filesystem now reflects download state
    // No need to update database `downloaded` field (deprecated approach)
    // Video metadata (file_path, size) could still be updated, but not required for state detection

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

/// Update a course's video availability status
///
/// Updates the `has_videos` field in the database after video detection.
/// This caches the video availability information to avoid repeated API calls.
#[tauri::command]
async fn update_course_has_videos(
    state: State<'_, AppState>,
    course_id: i64,
    has_videos: bool,
) -> Result<String, String> {
    let pool_guard = state.db_pool.lock().await;
    let pool = pool_guard.as_ref().ok_or("Database not initialized")?;

    db::update_course_has_videos(pool, course_id, has_videos)
        .await
        .map_err(|e| e.to_string())?;

    Ok(format!("Updated course {} video status to {}", course_id, has_videos))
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
            update_course_has_videos,
            pause_download,
            resume_download,
            stop_download,
            get_download_states,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    /// Helper function to setup test environment with database and storage
    async fn setup_test_env() -> (sqlx::SqlitePool, TempDir) {
        let temp_dir = TempDir::new().unwrap();
        let storage_path = temp_dir.path();

        // Create database
        let db_path = storage_path.join("test.db");
        let pool = db::init_db(db_path.to_str().unwrap()).await.unwrap();

        (pool, temp_dir)
    }

    #[tokio::test]
    async fn test_filesystem_state_detection_courses_with_files() {
        let (pool, temp_dir) = setup_test_env().await;
        let storage_path = temp_dir.path().to_path_buf();
        let courses_dir = storage_path.join("courses");
        fs::create_dir_all(&courses_dir).unwrap();

        // Insert test courses into database
        let courses = vec![
            db::CourseInfo {
                course_id: "6-001".to_string(),
                title: "Introduction to CS".to_string(),
                department: "EECS".to_string(),
                level: "Undergraduate".to_string(),
                url: "https://ocw.mit.edu/courses/6-001/".to_string(),
                description: Some("Test course".to_string()),
            },
            db::CourseInfo {
                course_id: "6-002".to_string(),
                title: "Advanced CS".to_string(),
                department: "EECS".to_string(),
                level: "Graduate".to_string(),
                url: "https://ocw.mit.edu/courses/6-002/".to_string(),
                description: None,
            },
        ];
        db::upsert_courses(&pool, &courses).await.unwrap();

        // Create ZIP file for first course (simulate download)
        fs::write(courses_dir.join("6-001.zip"), b"fake zip content").unwrap();

        // Query courses and compute filesystem state
        let mut courses = db::get_all_courses(&pool).await.unwrap();

        for course in &mut courses {
            let slug = course.url.trim_end_matches('/').split('/').last().unwrap_or("unknown");
            course.downloaded = download_state::is_course_downloaded_fs(&storage_path, slug);
        }

        // Verify results
        assert_eq!(courses.len(), 2);

        // First course should show as downloaded (file exists)
        let course_1 = courses.iter().find(|c| c.course_id == "6-001").unwrap();
        assert!(course_1.downloaded, "Course 6-001 should show as downloaded");

        // Second course should show as NOT downloaded (file doesn't exist)
        let course_2 = courses.iter().find(|c| c.course_id == "6-002").unwrap();
        assert!(!course_2.downloaded, "Course 6-002 should show as NOT downloaded");
    }

    #[tokio::test]
    async fn test_course_without_file_shows_not_downloaded() {
        let (pool, temp_dir) = setup_test_env().await;
        let storage_path = temp_dir.path().to_path_buf();

        // Insert course but don't create file
        let courses = vec![db::CourseInfo {
            course_id: "6-003".to_string(),
            title: "Test Course".to_string(),
            department: "EECS".to_string(),
            level: "Undergraduate".to_string(),
            url: "https://ocw.mit.edu/courses/6-003/".to_string(),
            description: None,
        }];
        db::upsert_courses(&pool, &courses).await.unwrap();

        // Query and compute state
        let mut courses = db::get_all_courses(&pool).await.unwrap();
        for course in &mut courses {
            let slug = course.url.trim_end_matches('/').split('/').last().unwrap_or("unknown");
            course.downloaded = download_state::is_course_downloaded_fs(&storage_path, slug);
        }

        // Verify course shows as not downloaded
        assert_eq!(courses.len(), 1);
        assert!(!courses[0].downloaded, "Course should show as NOT downloaded when file doesn't exist");
    }

    #[tokio::test]
    async fn test_manually_deleted_file_shows_not_downloaded() {
        let (pool, temp_dir) = setup_test_env().await;
        let storage_path = temp_dir.path().to_path_buf();
        let courses_dir = storage_path.join("courses");
        fs::create_dir_all(&courses_dir).unwrap();

        // Insert course
        let courses = vec![db::CourseInfo {
            course_id: "6-004".to_string(),
            title: "Test Course".to_string(),
            department: "EECS".to_string(),
            level: "Undergraduate".to_string(),
            url: "https://ocw.mit.edu/courses/6-004/".to_string(),
            description: None,
        }];
        db::upsert_courses(&pool, &courses).await.unwrap();

        // Create ZIP file
        let zip_path = courses_dir.join("6-004.zip");
        fs::write(&zip_path, b"fake zip content").unwrap();

        // First check - should show as downloaded
        let downloaded1 = download_state::is_course_downloaded_fs(&storage_path, "6-004");
        assert!(downloaded1, "Course should initially show as downloaded");

        // Manually delete the file (simulating user deletion)
        fs::remove_file(&zip_path).unwrap();

        // Second check - should show as NOT downloaded (self-healing)
        let downloaded2 = download_state::is_course_downloaded_fs(&storage_path, "6-004");
        assert!(!downloaded2, "Course should show as NOT downloaded after file deletion");
    }

    #[tokio::test]
    async fn test_video_filesystem_state_detection() {
        let (pool, temp_dir) = setup_test_env().await;
        let storage_path = temp_dir.path().to_path_buf();
        let video_dir = storage_path.join("courses").join("6-001").join("videos");
        fs::create_dir_all(&video_dir).unwrap();

        // Insert course
        let courses = vec![db::CourseInfo {
            course_id: "6-001".to_string(),
            title: "Test Course".to_string(),
            department: "EECS".to_string(),
            level: "Undergraduate".to_string(),
            url: "https://ocw.mit.edu/courses/6-001/".to_string(),
            description: None,
        }];
        db::upsert_courses(&pool, &courses).await.unwrap();
        let course_id = db::get_all_courses(&pool).await.unwrap()[0].id;

        // Insert videos with file_path set
        let video1_path = video_dir.join("lecture-01.mp4");
        let video2_path = video_dir.join("lecture-02.mp4");

        sqlx::query(
            r#"
            INSERT INTO course_content (course_id, content_type, title, url, file_path, size_bytes)
            VALUES (?, 'video', 'Lecture 1', 'https://youtube.com/watch?v=abc', ?, 1024)
            "#,
        )
        .bind(course_id)
        .bind(video1_path.to_str().unwrap())
        .execute(&pool)
        .await
        .unwrap();

        sqlx::query(
            r#"
            INSERT INTO course_content (course_id, content_type, title, url, file_path, size_bytes)
            VALUES (?, 'video', 'Lecture 2', 'https://youtube.com/watch?v=def', ?, 1024)
            "#,
        )
        .bind(course_id)
        .bind(video2_path.to_str().unwrap())
        .execute(&pool)
        .await
        .unwrap();

        // Create only first video file
        fs::write(&video1_path, b"fake video content").unwrap();

        // Query videos and compute filesystem state
        let mut videos = db::get_course_videos(&pool, course_id).await.unwrap();
        for video in &mut videos {
            if let Some(ref file_path) = video.file_path {
                video.downloaded = download_state::is_video_downloaded_fs(std::path::Path::new(file_path));
            } else {
                video.downloaded = false;
            }
        }

        // Verify results
        assert_eq!(videos.len(), 2);

        // First video should show as downloaded (file exists)
        assert!(videos[0].downloaded, "Video 1 should show as downloaded");

        // Second video should show as NOT downloaded (file doesn't exist)
        assert!(!videos[1].downloaded, "Video 2 should show as NOT downloaded");
    }

    #[tokio::test]
    async fn test_video_without_file_path_shows_not_downloaded() {
        let (pool, temp_dir) = setup_test_env().await;
        let storage_path = temp_dir.path().to_path_buf();

        // Insert course
        let courses = vec![db::CourseInfo {
            course_id: "6-001".to_string(),
            title: "Test Course".to_string(),
            department: "EECS".to_string(),
            level: "Undergraduate".to_string(),
            url: "https://ocw.mit.edu/courses/6-001/".to_string(),
            description: None,
        }];
        db::upsert_courses(&pool, &courses).await.unwrap();
        let course_id = db::get_all_courses(&pool).await.unwrap()[0].id;

        // Insert video WITHOUT file_path (not yet downloaded)
        sqlx::query(
            r#"
            INSERT INTO course_content (course_id, content_type, title, url, file_path, size_bytes)
            VALUES (?, 'video', 'Lecture 1', 'https://youtube.com/watch?v=abc', NULL, NULL)
            "#,
        )
        .bind(course_id)
        .execute(&pool)
        .await
        .unwrap();

        // Query and compute state
        let mut videos = db::get_course_videos(&pool, course_id).await.unwrap();
        for video in &mut videos {
            if let Some(ref file_path) = video.file_path {
                video.downloaded = download_state::is_video_downloaded_fs(std::path::Path::new(file_path));
            } else {
                video.downloaded = false;
            }
        }

        // Verify video shows as not downloaded
        assert_eq!(videos.len(), 1);
        assert!(!videos[0].downloaded, "Video without file_path should show as NOT downloaded");
    }

    #[tokio::test]
    async fn test_zero_byte_file_shows_not_downloaded() {
        let (pool, temp_dir) = setup_test_env().await;
        let storage_path = temp_dir.path().to_path_buf();
        let courses_dir = storage_path.join("courses");
        fs::create_dir_all(&courses_dir).unwrap();

        // Insert course
        let courses = vec![db::CourseInfo {
            course_id: "6-005".to_string(),
            title: "Test Course".to_string(),
            department: "EECS".to_string(),
            level: "Undergraduate".to_string(),
            url: "https://ocw.mit.edu/courses/6-005/".to_string(),
            description: None,
        }];
        db::upsert_courses(&pool, &courses).await.unwrap();

        // Create zero-byte file (failed download)
        fs::write(courses_dir.join("6-005.zip"), b"").unwrap();

        // Check filesystem state
        let downloaded = download_state::is_course_downloaded_fs(&storage_path, "6-005");

        // Verify course shows as not downloaded (zero-byte file detection)
        assert!(!downloaded, "Course with zero-byte file should show as NOT downloaded");
    }

    #[tokio::test]
    async fn test_video_filter_workflow() {
        let (pool, _temp_dir) = setup_test_env().await;

        // Step 1: Insert 3 courses
        let courses = vec![
            db::CourseInfo {
                course_id: "6-001".to_string(),
                title: "Course with Videos".to_string(),
                department: "EECS".to_string(),
                level: "Undergraduate".to_string(),
                url: "https://ocw.mit.edu/courses/6-001/".to_string(),
                description: None,
            },
            db::CourseInfo {
                course_id: "6-002".to_string(),
                title: "Course without Videos".to_string(),
                department: "EECS".to_string(),
                level: "Graduate".to_string(),
                url: "https://ocw.mit.edu/courses/6-002/".to_string(),
                description: None,
            },
            db::CourseInfo {
                course_id: "6-003".to_string(),
                title: "Course with Unknown Video Status".to_string(),
                department: "EECS".to_string(),
                level: "Undergraduate".to_string(),
                url: "https://ocw.mit.edu/courses/6-003/".to_string(),
                description: None,
            },
        ];
        db::upsert_courses(&pool, &courses).await.unwrap();

        // Get all courses to get their IDs
        let all_courses = db::get_all_courses(&pool).await.unwrap();
        assert_eq!(all_courses.len(), 3);

        // Step 2: Update video status for courses
        // Course 1: has videos (true)
        db::update_course_has_videos(&pool, all_courses[0].id, true).await.unwrap();

        // Course 2: no videos (false)
        db::update_course_has_videos(&pool, all_courses[1].id, false).await.unwrap();

        // Course 3: leave as NULL (unknown status)

        // Step 3: Query all courses to verify updates
        let all_courses_updated = db::get_all_courses(&pool).await.unwrap();
        assert_eq!(all_courses_updated.len(), 3);
        assert_eq!(all_courses_updated[0].has_videos, Some(true));
        assert_eq!(all_courses_updated[1].has_videos, Some(false));
        assert_eq!(all_courses_updated[2].has_videos, None);

        // Step 4: Filter courses to only show those with videos (has_videos = true)
        let courses_with_videos: Vec<_> = all_courses_updated
            .into_iter()
            .filter(|course| course.has_videos == Some(true))
            .collect();

        // Step 5: Assert only 1 course is returned (the one with has_videos = true)
        assert_eq!(courses_with_videos.len(), 1);
        assert_eq!(courses_with_videos[0].course_id, "6-001");
        assert_eq!(courses_with_videos[0].title, "Course with Videos");
    }
}
