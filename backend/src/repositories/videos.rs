use sqlx::{Result, SqlitePool};

use crate::{
    models::{Profile, Video},
    now,
};

pub async fn list(db: &SqlitePool) -> Result<Vec<Video>> {
    sqlx::query_as("SELECT * FROM videos ORDER BY id DESC")
        .fetch_all(db)
        .await
}

pub async fn insert_uploading(
    db: &SqlitePool,
    title: &str,
    upload_size: i64,
    profile: Profile,
) -> Result<i64> {
    let done = sqlx::query(
        "INSERT INTO videos (title, status, upload_size, created_at, quality, orientation)
         VALUES (?, 'uploading', ?, ?, ?, ?)",
    )
    .bind(title)
    .bind(upload_size)
    .bind(now())
    .bind(profile.quality)
    .bind(profile.orientation)
    .execute(db)
    .await?;
    Ok(done.last_insert_rowid())
}

pub async fn profile(db: &SqlitePool, id: i64) -> Result<Profile> {
    sqlx::query_as("SELECT quality, orientation FROM videos WHERE id = ?")
        .bind(id)
        .fetch_one(db)
        .await
}

/// Expected size, only while the video is still uploading.
pub async fn upload_size(db: &SqlitePool, id: i64) -> Result<Option<i64>> {
    sqlx::query_scalar("SELECT upload_size FROM videos WHERE id = ? AND status = 'uploading'")
        .bind(id)
        .fetch_optional(db)
        .await
}

pub async fn status(db: &SqlitePool, id: i64) -> Result<Option<String>> {
    sqlx::query_scalar("SELECT status FROM videos WHERE id = ?")
        .bind(id)
        .fetch_optional(db)
        .await
}

pub async fn mark_queued(db: &SqlitePool, id: i64) -> Result<()> {
    sqlx::query("UPDATE videos SET status = 'queued' WHERE id = ?")
        .bind(id)
        .execute(db)
        .await?;
    Ok(())
}

pub async fn requeue_processing(db: &SqlitePool) -> Result<()> {
    sqlx::query("UPDATE videos SET status = 'queued' WHERE status = 'processing'")
        .execute(db)
        .await?;
    Ok(())
}

/// Takes the oldest queued video and marks it as processing.
pub async fn claim_next_queued(db: &SqlitePool) -> Result<Option<i64>> {
    sqlx::query_scalar(
        "UPDATE videos SET status = 'processing' WHERE id =
           (SELECT id FROM videos WHERE status = 'queued' ORDER BY id LIMIT 1) RETURNING id",
    )
    .fetch_optional(db)
    .await
}

pub async fn mark_ready(
    db: &SqlitePool,
    id: i64,
    size: i64,
    duration: f64,
    width: i64,
    height: i64,
) -> Result<()> {
    sqlx::query(
        "UPDATE videos SET status = 'ready', size = ?, duration = ?, width = ?,
         height = ?, error = NULL WHERE id = ?",
    )
    .bind(size)
    .bind(duration)
    .bind(width)
    .bind(height)
    .bind(id)
    .execute(db)
    .await?;
    Ok(())
}

pub async fn mark_failed(db: &SqlitePool, id: i64, error: &str) -> Result<()> {
    sqlx::query("UPDATE videos SET status = 'failed', error = ? WHERE id = ?")
        .bind(error)
        .bind(id)
        .execute(db)
        .await?;
    Ok(())
}

/// Puts a failed video back in line. False if it is not a failed one.
pub async fn requeue_failed(db: &SqlitePool, id: i64) -> Result<bool> {
    let done = sqlx::query(
        "UPDATE videos SET status = 'queued', error = NULL WHERE id = ? AND status = 'failed'",
    )
    .bind(id)
    .execute(db)
    .await?;
    Ok(done.rows_affected() > 0)
}

/// False if the video is being processed or no longer exists.
/// One statement, so it cannot race with `claim_next_queued`.
pub async fn delete_unless_processing(db: &SqlitePool, id: i64) -> Result<bool> {
    let done = sqlx::query("DELETE FROM videos WHERE id = ? AND status != 'processing'")
        .bind(id)
        .execute(db)
        .await?;
    Ok(done.rows_affected() > 0)
}

pub async fn insert_downloading(
    db: &SqlitePool,
    title: &str,
    upload_size: i64,
    profile: Profile,
) -> Result<i64> {
    let done = sqlx::query(
        "INSERT INTO videos (title, status, upload_size, created_at, quality, orientation)
         VALUES (?, 'downloading', ?, ?, ?, ?)",
    )
    .bind(title)
    .bind(upload_size)
    .bind(now())
    .bind(profile.quality)
    .bind(profile.orientation)
    .execute(db)
    .await?;
    Ok(done.last_insert_rowid())
}

pub async fn count_downloading(db: &SqlitePool) -> Result<i64> {
    sqlx::query_scalar("SELECT COUNT(*) FROM videos WHERE status = 'downloading'")
        .fetch_one(db)
        .await
}

pub async fn downloading_ids(db: &SqlitePool) -> Result<Vec<i64>> {
    sqlx::query_scalar("SELECT id FROM videos WHERE status = 'downloading'")
        .fetch_all(db)
        .await
}

pub async fn is_downloading(db: &SqlitePool, id: i64) -> Result<bool> {
    let found: Option<i64> =
        sqlx::query_scalar("SELECT id FROM videos WHERE id = ? AND status = 'downloading'")
            .bind(id)
            .fetch_optional(db)
            .await?;
    Ok(found.is_some())
}

/// False if the video was deleted in the meantime.
pub async fn finish_download(db: &SqlitePool, id: i64, size: i64) -> Result<bool> {
    let done = sqlx::query(
        "UPDATE videos SET status = 'queued', upload_size = ?
         WHERE id = ? AND status = 'downloading'",
    )
    .bind(size)
    .bind(id)
    .execute(db)
    .await?;
    Ok(done.rows_affected() > 0)
}
