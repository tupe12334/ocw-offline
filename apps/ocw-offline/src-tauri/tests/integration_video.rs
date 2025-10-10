use ocw_offline_lib::{video_scraper, video_downloader, db};
use std::path::PathBuf;
use tokio;

/// Integration test: Scrape real MIT OCW course for videos
///
/// This test requires network access and will make real HTTP requests to MIT OCW.
/// Run manually with: cargo test -- --ignored test_scrape_real_ocw_course
#[tokio::test]
#[ignore]
async fn test_scrape_real_ocw_course() {
    // Use a known course with video lectures
    let course_url = "https://ocw.mit.edu/courses/6-006-introduction-to-algorithms-spring-2020/";

    println!("Testing video gallery detection for: {}", course_url);

    let has_videos = video_scraper::has_video_gallery(course_url)
        .await
        .expect("Failed to check for video gallery");

    println!("Has video gallery: {}", has_videos);

    if has_videos {
        let videos = video_scraper::extract_course_videos(course_url)
            .await
            .expect("Failed to extract videos");

        println!("Found {} videos", videos.len());

        assert!(!videos.is_empty(), "Should find videos in this course");

        // Verify video structure
        for video in videos.iter().take(3) {
            println!("Video: {} - {}", video.youtube_id, video.title);
            assert_eq!(video.youtube_id.len(), 11, "YouTube ID should be 11 characters");
            assert!(!video.title.is_empty(), "Video should have title");
            assert!(video.youtube_url.contains(&video.youtube_id), "URL should contain ID");
        }
    } else {
        println!("Warning: Course no longer has video gallery - test may need updating");
    }
}

/// Integration test: Full video download workflow with rustube
///
/// This test downloads a real (short) YouTube video using rustube.
/// Requires network access.
/// Run manually with: cargo test -- --ignored test_full_video_download_flow
#[tokio::test]
#[ignore]
async fn test_full_video_download_flow() {
    let storage = PathBuf::from("/tmp/ocw-test-video-rustube");
    let output_dir = storage.join("videos");

    // Clean up any previous test runs
    if output_dir.exists() {
        tokio::fs::remove_dir_all(&output_dir).await.ok();
    }

    tokio::fs::create_dir_all(&output_dir)
        .await
        .expect("Failed to create output directory");

    let manager = video_downloader::VideoDownloadManager::new(storage.clone());

    // Use "Me at the zoo" - first YouTube video (43 seconds, very small)
    let video = video_scraper::VideoInfo {
        youtube_id: "jNQXAC9IVRw".to_string(),
        title: "Test Video - Me at the zoo".to_string(),
        youtube_url: "https://www.youtube.com/watch?v=jNQXAC9IVRw".to_string(),
        lecture_number: Some(1),
    };

    println!("Testing video download: {}", video.title);

    let (tx, mut rx) = tokio::sync::mpsc::channel::<video_downloader::VideoDownloadProgress>(10);

    // Spawn progress listener
    let progress_task = tokio::spawn(async move {
        while let Some(progress) = rx.recv().await {
            println!(
                "Progress: {:?} - {:.1}%",
                progress.status,
                progress.percentage
            );
        }
    });

    let result = manager.download_video(
        &video,
        &output_dir,
        tx,
        1,
        1,
    )
    .await
    .expect("Download should succeed");

    assert!(result.success, "Download should succeed");
    assert!(result.file_path.is_some(), "Should have file path");
    assert!(result.file_size.is_some(), "Should have file size");

    let file_path = result.file_path.unwrap();
    assert!(file_path.exists(), "Downloaded file should exist");

    let file_size = result.file_size.unwrap();
    assert!(file_size > 0, "File should have non-zero size");

    println!("Successfully downloaded video to: {:?}", file_path);
    println!("File size: {} bytes ({:.2} MB)", file_size, file_size as f64 / 1024.0 / 1024.0);

    // Wait for progress task to finish
    progress_task.await.ok();

    // Cleanup
    tokio::fs::remove_dir_all(&storage).await.ok();
}

/// Integration test: Database persistence across video operations
///
/// Tests the full workflow: detect videos → save to DB → download → update DB
/// Run manually with: cargo test -- --ignored test_database_video_persistence
#[tokio::test]
#[ignore]
async fn test_database_video_persistence() {
    let db_path = "/tmp/ocw-test-video.db";

    // Clean up previous test database
    std::fs::remove_file(db_path).ok();

    // Initialize database
    let pool = db::init_db(db_path)
        .await
        .expect("Failed to initialize database");

    // 1. Insert a test course
    let course_info = db::CourseInfo {
        course_id: "test-6.006".to_string(),
        title: "Test Introduction to Algorithms".to_string(),
        department: "Electrical Engineering and Computer Science".to_string(),
        level: "Undergraduate".to_string(),
        url: "https://ocw.mit.edu/courses/6-006-introduction-to-algorithms-spring-2020/".to_string(),
        description: Some("Test course for video integration".to_string()),
    };

    db::upsert_courses(&pool, &[course_info])
        .await
        .expect("Failed to insert course");

    // Get the inserted course ID
    let courses = db::get_all_courses(&pool)
        .await
        .expect("Failed to get courses");
    let course_id = courses[0].id;

    println!("Created test course with ID: {}", course_id);

    // 2. Create test video metadata
    let videos = vec![
        video_scraper::VideoInfo {
            youtube_id: "dQw4w9WgXcQ".to_string(),
            title: "Lecture 1: Introduction".to_string(),
            youtube_url: "https://www.youtube.com/watch?v=dQw4w9WgXcQ".to_string(),
            lecture_number: Some(1),
        },
        video_scraper::VideoInfo {
            youtube_id: "abc123XYZ_-".to_string(),
            title: "Lecture 2: Algorithms".to_string(),
            youtube_url: "https://www.youtube.com/watch?v=abc123XYZ_-".to_string(),
            lecture_number: Some(2),
        },
    ];

    // 3. Insert videos into database
    db::insert_videos(&pool, course_id, &videos)
        .await
        .expect("Failed to insert videos");

    println!("Inserted {} videos into database", videos.len());

    // 4. Retrieve videos and verify
    let stored_videos = db::get_course_videos(&pool, course_id)
        .await
        .expect("Failed to retrieve videos");

    assert_eq!(stored_videos.len(), 2, "Should have 2 videos");
    assert_eq!(stored_videos[0].content_type, "video");
    assert_eq!(stored_videos[0].downloaded, false);
    assert_eq!(stored_videos[0].file_path, None);

    println!("Retrieved {} videos from database", stored_videos.len());

    // 5. Simulate download completion - update first video
    let download_path = PathBuf::from("/tmp/videos/lecture-1.mp4");
    let file_size = 52428800; // 50 MB

    db::update_video_download_status(
        &pool,
        course_id,
        &videos[0].youtube_id,
        &download_path,
        file_size,
    )
    .await
    .expect("Failed to update video status");

    println!("Updated video download status");

    // 6. Verify update
    let updated_videos = db::get_course_videos(&pool, course_id)
        .await
        .expect("Failed to retrieve updated videos");

    assert_eq!(updated_videos[0].downloaded, true);
    assert_eq!(
        updated_videos[0].file_path,
        Some("/tmp/videos/lecture-1.mp4".to_string())
    );
    assert_eq!(updated_videos[0].size_bytes, Some(file_size as i64));

    // Second video should still be undownloaded
    assert_eq!(updated_videos[1].downloaded, false);

    println!("Database persistence test completed successfully!");

    // Cleanup
    std::fs::remove_file(db_path).ok();
}

/// Integration test: Batch video download with concurrency
///
/// Tests downloading multiple videos concurrently.
/// Uses very short test videos to minimize test time.
/// Run manually with: cargo test -- --ignored test_batch_video_download
#[tokio::test]
#[ignore]
async fn test_batch_video_download() {
    let storage = PathBuf::from("/tmp/ocw-test-batch-videos");
    let output_dir = storage.join("videos");

    // Clean up
    if output_dir.exists() {
        tokio::fs::remove_dir_all(&output_dir).await.ok();
    }
    tokio::fs::create_dir_all(&output_dir)
        .await
        .expect("Failed to create output directory");

    let manager = video_downloader::VideoDownloadManager::new(storage.clone());

    // Use short test videos
    let videos = vec![
        video_scraper::VideoInfo {
            youtube_id: "jNQXAC9IVRw".to_string(), // Me at the zoo (43s)
            title: "Test Video 1".to_string(),
            youtube_url: "https://www.youtube.com/watch?v=jNQXAC9IVRw".to_string(),
            lecture_number: Some(1),
        },
        // Note: For testing purposes, we're only using one video to keep test fast
        // In production, add more test videos here
    ];

    println!("Testing batch download of {} videos", videos.len());

    let (tx, mut rx) = tokio::sync::mpsc::channel::<video_downloader::VideoDownloadProgress>(100);

    // Spawn progress listener
    let progress_task = tokio::spawn(async move {
        while let Some(progress) = rx.recv().await {
            println!(
                "Video {}/{}: {} - {:.1}%",
                progress.current_video,
                progress.total_videos,
                progress.title,
                progress.percentage
            );
        }
    });

    let results = manager
        .download_videos_batch(videos, &output_dir, 2, tx)
        .await
        .expect("Batch download should succeed");

    assert_eq!(results.len(), 1, "Should have 1 result");

    let success_count = results.iter().filter(|r| r.success).count();
    println!("Successfully downloaded {}/{} videos", success_count, results.len());

    for result in &results {
        if result.success {
            assert!(result.file_path.is_some());
            assert!(result.file_size.is_some());
            let file_path = result.file_path.as_ref().unwrap();
            assert!(file_path.exists(), "Downloaded file should exist");
            println!("✓ Downloaded: {:?}", file_path);
        } else {
            println!("✗ Failed: {} - {:?}", result.youtube_id, result.error);
        }
    }

    // Wait for progress task
    progress_task.await.ok();

    // Cleanup
    tokio::fs::remove_dir_all(&storage).await.ok();
}

/// Integration test: Video scraping error handling
///
/// Tests behavior when accessing courses without videos or invalid URLs.
/// Run manually with: cargo test -- --ignored test_video_scraping_errors
#[tokio::test]
#[ignore]
async fn test_video_scraping_errors() {
    // Test 1: Course without video gallery
    let no_video_course = "https://ocw.mit.edu/courses/res-tll-004-stem-concept-videos-fall-2013/";

    let has_videos = video_scraper::has_video_gallery(no_video_course)
        .await
        .expect("Should handle courses without videos");

    println!("Course without videos - has_video_gallery: {}", has_videos);

    // Test 2: Invalid URL
    let invalid_url = "https://ocw.mit.edu/courses/nonexistent-course-12345/";

    let has_videos_invalid = video_scraper::has_video_gallery(invalid_url)
        .await
        .expect("Should handle invalid URLs gracefully");

    assert!(!has_videos_invalid, "Invalid URL should return false");
    println!("Invalid URL handled gracefully");

    // Test 3: Extract from course with no videos should return empty vec
    if !has_videos {
        let videos = video_scraper::extract_course_videos(no_video_course)
            .await
            .expect("Should return empty vec for courses without videos");

        assert_eq!(videos.len(), 0, "Should have 0 videos");
        println!("Empty video list handled correctly");
    }
}
