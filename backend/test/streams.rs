use alunacast::{
    App, Inner,
    infra::telegram::Telegram,
    now,
    repositories::streams as repo,
    services::streams::{self, StreamInput},
    workers::supervisor,
};
use serde_json::{Value, json};
use std::{sync::Arc, time::Duration};

use crate::common::{app, code, ready_video};

/// Built from JSON, the same way a request reaches the service.
fn input(video_id: i64, changes: Value) -> StreamInput {
    let mut body = json!({
        "title": "radio", "video_id": video_id, "rtmp_url": "rtmp://a.example/live2",
        "stream_key": "abcd-1234", "loop_video": true, "start_at": null, "end_at": null,
    });
    for (k, v) in changes.as_object().unwrap() {
        body[k] = v.clone();
    }
    serde_json::from_value(body).unwrap()
}

async fn stored(app: &App) -> Value {
    serde_json::to_value(streams::list(app).await.unwrap()).unwrap()[0].clone()
}

#[test]
fn only_rtmp_targets_are_accepted() {
    for good in ["rtmp://a.example/live2/", "rtmps://a.example/live2"] {
        assert!(input(1, json!({ "rtmp_url": good })).validate().is_ok());
    }
    for bad in [
        "file:///etc/passwd",
        "-y",
        "http://x",
        "rtmp://",
        "rtmp://a b",
    ] {
        assert!(
            input(1, json!({ "rtmp_url": bad })).validate().is_err(),
            "{bad}"
        );
    }
    assert!(
        input(1, json!({ "stream_key": "k live=1" }))
            .validate()
            .is_err()
    );
}

#[test]
fn end_must_follow_start() {
    let start = now() + 100;
    let early = json!({ "start_at": start, "end_at": start - 50 });
    assert!(input(1, early).validate().is_err());
    let late = json!({ "start_at": start, "end_at": start + 50 });
    assert!(input(1, late).validate().is_ok());
}

#[tokio::test]
async fn needs_a_key_and_a_ready_video() {
    let (app, _dir) = app().await;
    let video = ready_video(&app).await;
    let no_key = streams::create(&app, input(video, json!({ "stream_key": "" }))).await;
    assert_eq!(code(no_key), "stream_key_required");
    let missing = streams::create(&app, input(999, json!({}))).await;
    assert_eq!(code(missing), "video_not_found");
}

#[tokio::test]
async fn key_is_stored_encrypted_and_kept_on_update() {
    let (app, _dir) = app().await;
    let video = ready_video(&app).await;
    let id = streams::create(&app, input(video, json!({})))
        .await
        .unwrap();

    let sealed = repo::launch_config(&app.db, id).await.unwrap();
    assert!(!sealed.stream_key_enc.contains("abcd-1234"));
    assert!(!stored(&app).await.to_string().contains("abcd-1234"));

    let rename = json!({ "title": "renamed", "stream_key": "" });
    streams::update(&app, id, input(video, rename))
        .await
        .unwrap();
    let after = repo::launch_config(&app.db, id).await.unwrap();
    assert_eq!(
        app.cipher.decrypt(&after.stream_key_enc).unwrap(),
        "abcd-1234"
    );
}

#[tokio::test]
async fn start_stop_and_delete() {
    let (app, _dir) = app().await;
    let video = ready_video(&app).await;
    let later = json!({ "start_at": now() + 3600 });
    let id = streams::create(&app, input(video, later)).await.unwrap();
    assert_eq!(stored(&app).await["desired"], "scheduled");

    streams::start(&app, id).await.unwrap();
    assert_eq!(stored(&app).await["desired"], "live");
    assert_eq!(code(streams::delete(&app, id).await), "stream_busy_or_gone");

    streams::stop(&app, id).await.unwrap();
    streams::delete(&app, id).await.unwrap();
    assert_eq!(code(streams::start(&app, id).await), "not_found");
}

#[tokio::test]
async fn schedule_becomes_live_and_then_ends() {
    let (app, _dir) = app().await;
    let video = ready_video(&app).await;
    let start = now() + 100;
    let window = json!({ "start_at": start, "end_at": start + 100 });
    streams::create(&app, input(video, window)).await.unwrap();

    repo::start_due(&app.db, start).await.unwrap();
    assert_eq!(stored(&app).await["desired"], "live");
    repo::stop_ended(&app.db, start + 100).await.unwrap();
    assert_eq!(stored(&app).await["desired"], "stopped");
}

#[tokio::test]
async fn logs_survive_a_restart_and_go_with_the_stream() {
    let (app, dir) = app().await;
    let video = ready_video(&app).await;
    let id = streams::create(&app, input(video, json!({})))
        .await
        .unwrap();
    let file = dir.path().join("logs").join(format!("{id}.log"));
    std::fs::write(&file, "1 Connecting...\n2 Live\n").unwrap();

    let restarted = Inner::open(dir.path()).await.unwrap();
    assert_eq!(streams::logs(&restarted, id), ["1 Connecting...", "2 Live"]);
    streams::delete(&restarted, id).await.unwrap();
    assert!(!file.exists());
}

#[tokio::test]
async fn a_stream_that_keeps_failing_sends_one_alert_without_the_key() {
    let (sent, mut received) = tokio::sync::mpsc::unbounded_channel::<String>();
    let fake = axum::Router::new().fallback(move |body: String| async move {
        sent.send(body).unwrap();
    });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base_url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(axum::serve(listener, fake).into_future());

    let (mut app, _dir) = app().await;
    Arc::get_mut(&mut app).unwrap().telegram = Some(Telegram {
        base_url,
        bot_token: "1:test".into(),
        chat_id: "42".into(),
    });
    // The video file does not exist, so every attempt fails.
    let video = ready_video(&app).await;
    let id = streams::create(&app, input(video, json!({})))
        .await
        .unwrap();
    streams::start(&app, id).await.unwrap();
    let worker = tokio::spawn(supervisor::run(app.clone()));

    let wait = Duration::from_secs(20);
    let body = tokio::time::timeout(wait, received.recv())
        .await
        .unwrap()
        .unwrap();
    assert!(
        body.contains("chat_id=42") && body.contains("radio"),
        "{body}"
    );
    assert!(!body.contains("abcd-1234"), "{body}");
    // The next failure, 8 seconds later, stays quiet.
    let more = tokio::time::timeout(Duration::from_secs(10), received.recv()).await;
    assert!(more.is_err());

    app.shutdown.cancel();
    worker.await.unwrap();
}
