use sqlx::{Result, SqlitePool};

use crate::{models::Stream, now};

/// Values written when a stream is created or edited.
pub struct Fields<'a> {
    pub title: &'a str,
    pub video_id: i64,
    pub rtmp_url: &'a str,
    pub loop_video: bool,
    pub desired: &'a str,
    pub start_at: Option<i64>,
    pub end_at: Option<i64>,
}

/// What the supervisor needs to launch FFmpeg.
#[derive(sqlx::FromRow)]
pub struct LaunchConfig {
    pub video_id: i64,
    pub rtmp_url: String,
    pub stream_key_enc: String,
    pub loop_video: bool,
}

pub async fn list(db: &SqlitePool) -> Result<Vec<Stream>> {
    sqlx::query_as(
        "SELECT s.id, s.title, s.video_id, v.title AS video_title, s.rtmp_url, s.loop_video,
                s.desired, s.start_at, s.end_at
         FROM streams s JOIN videos v ON v.id = s.video_id ORDER BY s.id DESC",
    )
    .fetch_all(db)
    .await
}

pub async fn title(db: &SqlitePool, id: i64) -> Result<String> {
    sqlx::query_scalar("SELECT title FROM streams WHERE id = ?")
        .bind(id)
        .fetch_one(db)
        .await
}

pub async fn count_by_video(db: &SqlitePool, video_id: i64) -> Result<i64> {
    sqlx::query_scalar("SELECT COUNT(*) FROM streams WHERE video_id = ?")
        .bind(video_id)
        .fetch_one(db)
        .await
}

pub async fn insert(db: &SqlitePool, f: Fields<'_>, stream_key_enc: &str) -> Result<i64> {
    let done = sqlx::query(
        "INSERT INTO streams (title, video_id, rtmp_url, stream_key_enc, loop_video, desired,
                              start_at, end_at, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(f.title)
    .bind(f.video_id)
    .bind(f.rtmp_url)
    .bind(stream_key_enc)
    .bind(f.loop_video)
    .bind(f.desired)
    .bind(f.start_at)
    .bind(f.end_at)
    .bind(now())
    .execute(db)
    .await?;
    Ok(done.last_insert_rowid())
}

/// `None` keeps the current key. False if the stream is live or gone.
pub async fn update_unless_live(
    db: &SqlitePool,
    id: i64,
    f: Fields<'_>,
    stream_key_enc: Option<String>,
) -> Result<bool> {
    let done = sqlx::query(
        "UPDATE streams SET title = ?, video_id = ?, rtmp_url = ?,
                stream_key_enc = COALESCE(?, stream_key_enc), loop_video = ?, desired = ?,
                start_at = ?, end_at = ? WHERE id = ? AND desired != 'live'",
    )
    .bind(f.title)
    .bind(f.video_id)
    .bind(f.rtmp_url)
    .bind(stream_key_enc)
    .bind(f.loop_video)
    .bind(f.desired)
    .bind(f.start_at)
    .bind(f.end_at)
    .bind(id)
    .execute(db)
    .await?;
    Ok(done.rows_affected() > 0)
}

pub async fn delete_unless_live(db: &SqlitePool, id: i64) -> Result<bool> {
    let done = sqlx::query("DELETE FROM streams WHERE id = ? AND desired != 'live'")
        .bind(id)
        .execute(db)
        .await?;
    Ok(done.rows_affected() > 0)
}

pub async fn set_live(db: &SqlitePool, id: i64) -> Result<bool> {
    // An end time already in the past would stop the stream at once, so drop it.
    let done = sqlx::query(
        "UPDATE streams SET desired = 'live', start_at = NULL,
                end_at = CASE WHEN end_at <= ? THEN NULL ELSE end_at END WHERE id = ?",
    )
    .bind(now())
    .bind(id)
    .execute(db)
    .await?;
    Ok(done.rows_affected() > 0)
}

pub async fn set_stopped(db: &SqlitePool, id: i64) -> Result<bool> {
    let done = sqlx::query("UPDATE streams SET desired = 'stopped', start_at = NULL WHERE id = ?")
        .bind(id)
        .execute(db)
        .await?;
    Ok(done.rows_affected() > 0)
}

/// A non-looping video reached its end.
pub async fn finish_live(db: &SqlitePool, id: i64) -> Result<()> {
    sqlx::query("UPDATE streams SET desired = 'stopped' WHERE id = ? AND desired = 'live'")
        .bind(id)
        .execute(db)
        .await?;
    Ok(())
}

pub async fn stop_ended(db: &SqlitePool, time: i64) -> Result<()> {
    sqlx::query(
        "UPDATE streams SET desired = 'stopped', start_at = NULL
         WHERE desired != 'stopped' AND end_at <= ?",
    )
    .bind(time)
    .execute(db)
    .await?;
    Ok(())
}

pub async fn start_due(db: &SqlitePool, time: i64) -> Result<()> {
    sqlx::query(
        "UPDATE streams SET desired = 'live', start_at = NULL
         WHERE desired = 'scheduled' AND start_at <= ?",
    )
    .bind(time)
    .execute(db)
    .await?;
    Ok(())
}

pub async fn live_ids(db: &SqlitePool) -> Result<Vec<i64>> {
    sqlx::query_scalar("SELECT id FROM streams WHERE desired = 'live'")
        .fetch_all(db)
        .await
}

pub async fn launch_config(db: &SqlitePool, id: i64) -> Result<LaunchConfig> {
    sqlx::query_as(
        "SELECT video_id, rtmp_url, stream_key_enc, loop_video FROM streams WHERE id = ?",
    )
    .bind(id)
    .fetch_one(db)
    .await
}
