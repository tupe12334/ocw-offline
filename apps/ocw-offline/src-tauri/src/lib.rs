mod db;
mod downloader;
mod video_scraper;
mod video_downloader;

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

// Removed: fetch_courses - Frontend now uses ocw-sdk directly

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

    // Construct download URL
    let download_url = format!("https://ocw.mit.edu/courses/{}/{}.zip", slug, slug);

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
            get_all_courses,
            download_course,
            get_storage_path,
            load_cached_courses,
            save_courses,
            get_sync_metadata,
            check_and_auto_sync,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
