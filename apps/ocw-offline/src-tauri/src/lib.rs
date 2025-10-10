mod db;
mod downloader;
mod scraper;

use anyhow::Result;
use std::path::PathBuf;
use tauri::State;
use tokio::sync::Mutex;

pub struct AppState {
    db_pool: Mutex<Option<sqlx::SqlitePool>>,
    storage_path: Mutex<PathBuf>,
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

    *state.db_pool.lock().await = Some(pool);

    Ok("Database initialized successfully".to_string())
}

#[tauri::command]
async fn fetch_courses(state: State<'_, AppState>) -> Result<Vec<scraper::CourseInfo>, String> {
    let courses = scraper::fetch_course_catalog()
        .await
        .map_err(|e| e.to_string())?;

    Ok(courses)
}

#[tauri::command]
async fn get_all_courses(state: State<'_, AppState>) -> Result<Vec<db::Course>, String> {
    let pool_guard = state.db_pool.lock().await;
    let pool = pool_guard.as_ref().ok_or("Database not initialized")?;

    let courses = db::get_all_courses(pool)
        .await
        .map_err(|e| e.to_string())?;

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

    // Use the helper function to get download URL
    let download_url = scraper::get_course_download_url(&course_url);

    // Download the ZIP file
    let destination = courses_dir.join(format!("{}.zip", slug));

    downloader::download_file(&download_url, &destination, None::<fn(downloader::DownloadProgress)>)
        .await
        .map_err(|e| format!("Download failed: {}", e))?;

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

    let courses = db::get_all_courses(pool)
        .await
        .map_err(|e| e.to_string())?;

    Ok(courses)
}

#[tauri::command]
async fn save_courses(
    state: State<'_, AppState>,
    courses: Vec<scraper::CourseInfo>,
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
) -> Result<String, String> {
    let pool_guard = state.db_pool.lock().await;
    let pool = pool_guard
        .as_ref()
        .ok_or("Database not initialized")?;

    let metadata = db::get_sync_metadata(pool)
        .await
        .map_err(|e| e.to_string())?;

    let should_sync = match metadata {
        None => true,  // Never synced
        Some(meta) => {
            // Check if last sync > 7 days ago
            let last_sync = chrono::DateTime::parse_from_rfc3339(&meta.last_sync_timestamp)
                .map_err(|e| e.to_string())?;
            let now = chrono::Utc::now();
            let duration = now.signed_duration_since(last_sync);

            duration.num_days() >= 7
        }
    };

    if should_sync {
        // Spawn background sync task
        let pool_clone = pool.clone();
        tokio::spawn(async move {
            if let Err(e) = perform_background_sync(&pool_clone).await {
                eprintln!("Background sync failed: {}", e);
            }
        });

        Ok("Background sync started".to_string())
    } else {
        Ok("Cache is fresh, no sync needed".to_string())
    }
}

async fn perform_background_sync(pool: &sqlx::SqlitePool) -> Result<()> {
    // Update status to in_progress
    db::update_sync_metadata(pool, "in_progress", 0, None).await?;

    // Fetch courses
    match scraper::fetch_course_catalog().await {
        Ok(courses) => {
            let count = db::upsert_courses(pool, &courses).await?;
            db::update_sync_metadata(pool, "success", count as i64, None).await?;
            Ok(())
        }
        Err(e) => {
            db::update_sync_metadata(pool, "failed", 0, Some(&e.to_string())).await?;
            Err(e)
        }
    }
}

#[tauri::command]
async fn manual_sync_courses(
    state: State<'_, AppState>
) -> Result<String, String> {
    let pool_guard = state.db_pool.lock().await;
    let pool = pool_guard
        .as_ref()
        .ok_or("Database not initialized")?;

    // Mark as in progress
    db::update_sync_metadata(pool, "in_progress", 0, None)
        .await
        .map_err(|e| e.to_string())?;

    // Fetch courses
    let courses = scraper::fetch_course_catalog()
        .await
        .map_err(|e| {
            let _ = futures::executor::block_on(
                db::update_sync_metadata(pool, "failed", 0, Some(&e.to_string()))
            );
            e.to_string()
        })?;

    // Save courses
    let count = db::upsert_courses(pool, &courses)
        .await
        .map_err(|e| e.to_string())?;

    // Update metadata
    db::update_sync_metadata(pool, "success", count as i64, None)
        .await
        .map_err(|e| e.to_string())?;

    Ok(format!("Successfully synced {} courses", count))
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
        })
        .invoke_handler(tauri::generate_handler![
            init_app,
            fetch_courses,
            get_all_courses,
            download_course,
            get_storage_path,
            load_cached_courses,
            save_courses,
            get_sync_metadata,
            check_and_auto_sync,
            manual_sync_courses,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
