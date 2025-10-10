mod db;
mod downloader;
mod scraper;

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
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
