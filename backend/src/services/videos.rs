//! Video library: resumable upload and deletion.

use std::io::ErrorKind;

use tokio::io::{AsyncSeekExt, AsyncWriteExt, SeekFrom};

use crate::{
    App,
    models::{Profile, Video},
    repositories::{streams, videos},
    services::error::{ServiceError, ServiceResult},
};

pub const MAX_CHUNK: usize = 16 * 1024 * 1024;
/// Never let uploads take the last of the disk: SQLite needs room too.
pub const DISK_RESERVE: u64 = 1024 * 1024 * 1024;

pub async fn list(app: &App) -> ServiceResult<Vec<Video>> {
    let mut all = videos::list(&app.db).await?;
    // Until the file is complete, `size` reports how much has arrived.
    let partial = |status: &str| status == "downloading" || status == "uploading";
    for video in all.iter_mut().filter(|v| partial(&v.status)) {
        let arrived = tokio::fs::metadata(app.upload_path(video.id)).await;
        video.size = arrived.ok().map(|m| m.len() as i64);
    }
    let converting = *app.converting.lock().unwrap_or_else(|e| e.into_inner());
    for video in &mut all {
        video.can_retry = video.status == "failed" && app.upload_path(video.id).exists();
        video.progress = converting
            .filter(|(id, _)| *id == video.id && video.status == "processing")
            .map(|(_, ratio)| ratio);
    }
    Ok(all)
}

/// Registers an upload and returns the new video id.
pub async fn create(app: &App, title: &str, size: i64, profile: Profile) -> ServiceResult<i64> {
    let title = title.trim();
    if title.is_empty() || size <= 0 {
        return Err(ServiceError::invalid("title_and_size_required"));
    }
    // The upload and its normalised copy exist side by side for a while.
    let needed = (size as u64).saturating_mul(2).saturating_add(DISK_RESERVE);
    if fs4::available_space(&app.data_dir)? < needed {
        return Err(ServiceError::out_of_space("not_enough_disk"));
    }
    let id = videos::insert_uploading(&app.db, title, size, profile).await?;
    tokio::fs::File::create(app.upload_path(id)).await?;
    Ok(id)
}

async fn expected_size(app: &App, id: i64) -> ServiceResult<u64> {
    let size = videos::upload_size(&app.db, id).await?;
    size.map(|s| s as u64).ok_or(ServiceError::NotFound)
}

/// The preview picture, as JPEG.
pub async fn thumbnail(app: &App, id: i64) -> ServiceResult<Vec<u8>> {
    match tokio::fs::read(app.thumbnail_path(id)).await {
        Ok(bytes) => Ok(bytes),
        Err(e) if e.kind() == ErrorKind::NotFound => Err(ServiceError::NotFound),
        Err(e) => Err(e.into()),
    }
}

/// Where a broken upload should continue.
pub async fn upload_offset(app: &App, id: i64) -> ServiceResult<u64> {
    expected_size(app, id).await?;
    Ok(tokio::fs::metadata(app.upload_path(id)).await?.len())
}

/// Appends one chunk and returns the new offset.
pub async fn append_chunk(app: &App, id: i64, offset: u64, chunk: &[u8]) -> ServiceResult<u64> {
    let _guard = app.upload_lock.lock().await;
    let total = expected_size(app, id).await?;
    let mut file = tokio::fs::OpenOptions::new()
        .write(true)
        .open(app.upload_path(id))
        .await?;
    let current = file.metadata().await?.len();
    if offset != current {
        return Err(ServiceError::conflict("offset_mismatch"));
    }
    let new_len = current + chunk.len() as u64;
    if new_len > total {
        return Err(ServiceError::invalid("data_exceeds_size"));
    }
    if fs4::available_space(&app.data_dir)? < DISK_RESERVE {
        return Err(ServiceError::out_of_space("disk_almost_full"));
    }
    file.seek(SeekFrom::End(0)).await?;
    let written = async {
        file.write_all(chunk).await?;
        file.flush().await
    }
    .await;
    if let Err(e) = written {
        // Drop the partial chunk so the client can resend it.
        let _ = file.set_len(current).await;
        return Err(e.into());
    }
    if new_len == total {
        file.sync_all().await?;
        videos::mark_queued(&app.db, id).await?;
        app.media_wake.notify_one();
    }
    Ok(new_len)
}

/// Prepares a failed video again from the upload that was kept.
pub async fn retry(app: &App, id: i64) -> ServiceResult<()> {
    let _guard = app.upload_lock.lock().await;
    if !app.upload_path(id).exists() || !videos::requeue_failed(&app.db, id).await? {
        return Err(ServiceError::conflict("cannot_retry"));
    }
    app.media_wake.notify_one();
    Ok(())
}

pub async fn delete(app: &App, id: i64) -> ServiceResult<()> {
    let _guard = app.upload_lock.lock().await;
    if streams::count_by_video(&app.db, id).await? > 0 {
        return Err(ServiceError::conflict("video_in_use"));
    }
    if !videos::delete_unless_processing(&app.db, id).await? {
        return Err(ServiceError::conflict("video_busy_or_gone"));
    }
    for path in [
        app.upload_path(id),
        app.video_path(id),
        app.thumbnail_path(id),
    ] {
        match tokio::fs::remove_file(&path).await {
            Err(e) if e.kind() != ErrorKind::NotFound => {
                tracing::warn!("cannot delete {}: {e}", path.display());
            }
            _ => {}
        }
    }
    Ok(())
}
