use alunacast::{
    models::{Orientation, Profile, Quality},
    repositories::videos as repo,
    services::{import, streams, videos},
};
use serde_json::json;

use crate::common::{app, code, ready_video};

#[tokio::test]
async fn rejects_an_empty_title_or_size_and_oversized_files() {
    let (app, _dir) = app().await;
    let blank = videos::create(&app, " ", 10, Profile::default()).await;
    assert_eq!(code(blank), "title_and_size_required");
    let empty = videos::create(&app, "clip", 0, Profile::default()).await;
    assert_eq!(code(empty), "title_and_size_required");
    let huge = videos::create(&app, "clip", i64::MAX, Profile::default()).await;
    assert_eq!(code(huge), "not_enough_disk");
}

#[tokio::test]
async fn upload_continues_from_the_server_offset() {
    let (app, _dir) = app().await;
    let id = videos::create(&app, "clip", 6, Profile::default())
        .await
        .unwrap();

    assert_eq!(videos::append_chunk(&app, id, 0, b"abc").await.unwrap(), 3);
    assert_eq!(videos::upload_offset(&app, id).await.unwrap(), 3);
    let repeated = videos::append_chunk(&app, id, 0, b"abc").await;
    assert_eq!(code(repeated), "offset_mismatch");
    let too_much = videos::append_chunk(&app, id, 3, b"defg").await;
    assert_eq!(code(too_much), "data_exceeds_size");

    assert_eq!(videos::append_chunk(&app, id, 3, b"def").await.unwrap(), 6);
    assert_eq!(std::fs::read(app.upload_path(id)).unwrap(), b"abcdef");
    let status = repo::status(&app.db, id).await.unwrap();
    assert_eq!(status.as_deref(), Some("queued"));
}

#[tokio::test]
async fn delete_removes_the_files() {
    let (app, _dir) = app().await;
    let id = videos::create(&app, "clip", 6, Profile::default())
        .await
        .unwrap();
    assert!(app.upload_path(id).exists());
    videos::delete(&app, id).await.unwrap();
    assert!(!app.upload_path(id).exists());
    assert!(videos::list(&app).await.unwrap().is_empty());
}

#[tokio::test]
async fn a_video_in_use_or_processing_stays() {
    let (app, _dir) = app().await;
    let used = ready_video(&app).await;
    let input = json!({
        "title": "s", "video_id": used, "rtmp_url": "rtmp://a", "stream_key": "k",
        "loop_video": true, "start_at": null, "end_at": null,
    });
    streams::create(&app, serde_json::from_value(input).unwrap())
        .await
        .unwrap();
    assert_eq!(code(videos::delete(&app, used).await), "video_in_use");

    let busy = repo::insert_uploading(&app.db, "b", 1, Profile::default())
        .await
        .unwrap();
    repo::mark_queued(&app.db, busy).await.unwrap();
    assert_eq!(repo::claim_next_queued(&app.db).await.unwrap(), Some(busy));
    assert_eq!(code(videos::delete(&app, busy).await), "video_busy_or_gone");
}

#[tokio::test]
async fn the_chosen_quality_is_stored_with_the_video() {
    let (app, _dir) = app().await;
    let profile = Profile {
        quality: Quality::P720,
        orientation: Orientation::Portrait,
    };
    let id = videos::create(&app, "clip", 6, profile).await.unwrap();
    let stored = repo::profile(&app.db, id).await.unwrap();
    assert_eq!(stored.quality, Quality::P720);
    assert_eq!(stored.orientation, Orientation::Portrait);

    let listed = serde_json::to_value(videos::list(&app).await.unwrap()).unwrap();
    assert_eq!(listed[0]["quality"], "720p");
    assert_eq!(listed[0]["orientation"], "portrait");
    let missing = videos::thumbnail(&app, id).await;
    assert_eq!(code(missing), "not_found");
}

#[test]
fn only_google_drive_links_yield_a_file_id() {
    let id = "1AbC-def_ghIJklmnop";
    for link in [
        format!("https://drive.google.com/file/d/{id}/view?usp=sharing"),
        format!("https://drive.google.com/open?id={id}"),
        format!("  https://drive.google.com/uc?export=download&id={id}  "),
    ] {
        assert_eq!(import::drive_file_id(&link), Some(id), "{link}");
    }
    for link in [
        format!("https://evil.example/file/d/{id}"),
        format!("https://drive.google.com.evil.example/file/d/{id}"),
        format!("http://drive.google.com/file/d/{id}"),
        "https://drive.google.com/file/d/short/view".into(),
        "file:///etc/passwd".into(),
    ] {
        assert_eq!(import::drive_file_id(&link), None, "{link}");
    }
}

#[test]
fn the_title_is_the_downloaded_file_name() {
    let title = import::title_from(r#"attachment; filename="Lofi malam.v2.mp4""#);
    assert_eq!(title.as_deref(), Some("Lofi malam.v2"));
    assert_eq!(import::title_from("attachment"), None);
}

#[tokio::test]
async fn an_interrupted_download_is_reported_not_left_running() {
    let (app, _dir) = app().await;
    let id = repo::insert_downloading(&app.db, "clip", 10, Profile::default())
        .await
        .unwrap();
    std::fs::write(app.upload_path(id), b"part").unwrap();
    assert_eq!(videos::list(&app).await.unwrap()[0].size, Some(4));

    import::fail_interrupted(&app).await.unwrap();
    let video = &videos::list(&app).await.unwrap()[0];
    assert_eq!(video.status, "failed");
    assert_eq!(video.error.as_deref(), Some("download_interrupted"));
    assert!(!app.upload_path(id).exists());
}

#[tokio::test]
async fn a_failed_video_can_be_retried_while_its_upload_is_kept() {
    let (app, _dir) = crate::common::app().await;
    let id =
        alunacast::repositories::videos::insert_uploading(&app.db, "clip", 3, Default::default())
            .await
            .unwrap();
    alunacast::repositories::videos::mark_failed(&app.db, id, "conversion_failed")
        .await
        .unwrap();
    let gone = alunacast::services::videos::retry(&app, id).await;
    assert_eq!(crate::common::code(gone), "cannot_retry");

    std::fs::write(app.upload_path(id), b"abc").unwrap();
    let listed = alunacast::services::videos::list(&app).await.unwrap();
    assert!(listed[0].can_retry);
    alunacast::services::videos::retry(&app, id).await.unwrap();
    let listed = alunacast::services::videos::list(&app).await.unwrap();
    assert_eq!(listed[0].status, "queued");
    let again = alunacast::services::videos::retry(&app, id).await;
    assert_eq!(crate::common::code(again), "cannot_retry");
}
