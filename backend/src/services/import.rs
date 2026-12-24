//! Import from a publicly shared Google Drive link: the server downloads the file
//! itself, so it never has to pass through the user's own connection.

use std::{io::ErrorKind, time::Duration};

use reqwest::{Response, header};
use tokio::io::AsyncWriteExt;

use crate::{
    App, env_or,
    models::Profile,
    repositories::videos,
    services::{
        error::{ServiceError, ServiceResult},
        videos::DISK_RESERVE,
    },
};

const MAX_PARALLEL: i64 = 2;
/// How much is downloaded between two looks at the disk and at the video row.
const CHECK_EVERY: u64 = 8 * 1024 * 1024;

/// The file id in a Drive share link. Only the id is used afterwards, so the server
/// can never be talked into requesting some other address.
pub fn drive_file_id(link: &str) -> Option<&str> {
    let rest = link.trim().strip_prefix("https://")?;
    let (host, path) = rest.split_once('/')?;
    if !matches!(
        host,
        "drive.google.com" | "docs.google.com" | "drive.usercontent.google.com"
    ) {
        return None;
    }
    let id = match path.split_once("file/d/") {
        Some((_, after)) => after,
        None => path
            .split_once('?')?
            .1
            .split('&')
            .find_map(|pair| pair.strip_prefix("id="))?,
    };
    let id = id.split(['/', '?', '&', '#']).next()?;
    let valid = id.len() >= 10
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    valid.then_some(id)
}

/// The video title from a `Content-Disposition` header: the file name without extension.
pub fn title_from(disposition: &str) -> Option<String> {
    let name = disposition.split_once("filename=\"")?.1.split('"').next()?;
    let stem = name.rsplit_once('.').map_or(name, |(stem, _)| stem);
    let stem = stem.trim();
    (!stem.is_empty()).then(|| stem.chars().take(200).collect())
}

/// Checks the link, registers the video and downloads it in the background.
pub async fn start(app: &App, link: &str, profile: Profile) -> ServiceResult<i64> {
    let file_id = drive_file_id(link).ok_or_else(|| ServiceError::invalid("invalid_drive_link"))?;
    if videos::count_downloading(&app.db).await? >= MAX_PARALLEL {
        return Err(ServiceError::conflict("too_many_downloads"));
    }
    let response = request(file_id).await?;
    let headers = response.headers();
    let text = |name| {
        headers
            .get(name)
            .map(|v| String::from_utf8_lossy(v.as_bytes()).into_owned())
    };
    // A private or missing file answers with a web page instead of the file.
    let is_page = text(header::CONTENT_TYPE).is_some_and(|t| t.starts_with("text/html"));
    if !response.status().is_success() || is_page {
        return Err(ServiceError::invalid("drive_not_public"));
    }

    let size = response.content_length().unwrap_or(0);
    let needed = size.saturating_mul(2).saturating_add(DISK_RESERVE);
    if fs4::available_space(&app.data_dir)? < needed {
        return Err(ServiceError::out_of_space("not_enough_disk"));
    }
    let title = text(header::CONTENT_DISPOSITION)
        .and_then(|d| title_from(&d))
        .unwrap_or_else(|| format!("Google Drive {}", &file_id[..8]));

    let id = videos::insert_downloading(&app.db, &title, size as i64, profile).await?;
    tokio::fs::File::create(app.upload_path(id)).await?;
    tokio::spawn(finish(app.clone(), id, response));
    Ok(id)
}

async fn request(file_id: &str) -> ServiceResult<Response> {
    // Overridable so the end-to-end test can stand in for Google.
    let base = env_or("DRIVE_URL", "https://drive.usercontent.google.com/download");
    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(15))
        .read_timeout(Duration::from_secs(60))
        .build()?;
    client
        .get(base)
        .query(&[("id", file_id), ("export", "download"), ("confirm", "t")])
        .send()
        .await
        .map_err(|e| {
            tracing::warn!("cannot reach Google Drive: {e}");
            ServiceError::invalid("drive_unreachable")
        })
}

async fn finish(app: App, id: i64, response: Response) {
    let result = tokio::select! {
        _ = app.shutdown.cancelled() => return,
        r = receive(&app, id, response) => r,
    };
    let code = match result {
        Ok(()) => return,
        Err(e) => {
            tracing::warn!("download of video {id} failed: {e:#}");
            if e.to_string() == "disk_almost_full" {
                "disk_almost_full"
            } else {
                "download_failed"
            }
        }
    };
    remove_partial(&app, id).await;
    if let Err(e) = videos::mark_failed(&app.db, id, code).await {
        tracing::error!("cannot mark video {id} as failed: {e}");
    }
}

/// Streams the body to disk and queues the video for preparation.
async fn receive(app: &App, id: i64, mut response: Response) -> anyhow::Result<()> {
    let expected = response.content_length();
    let mut file = tokio::fs::File::create(app.upload_path(id)).await?;
    let (mut written, mut next_check) = (0u64, CHECK_EVERY);
    while let Some(chunk) = response.chunk().await? {
        file.write_all(&chunk).await?;
        written += chunk.len() as u64;
        if written >= next_check {
            next_check = written + CHECK_EVERY;
            if fs4::available_space(&app.data_dir)? < DISK_RESERVE {
                anyhow::bail!("disk_almost_full");
            }
            if !videos::is_downloading(&app.db, id).await? {
                drop(file);
                remove_partial(app, id).await; // Deleted by the user.
                return Ok(());
            }
        }
    }
    anyhow::ensure!(
        written > 0 && expected.is_none_or(|n| n == written),
        "download ended after {written} bytes"
    );
    file.sync_all().await?;
    drop(file);
    if videos::finish_download(&app.db, id, written as i64).await? {
        app.media_wake.notify_one();
    } else {
        remove_partial(app, id).await;
    }
    Ok(())
}

async fn remove_partial(app: &App, id: i64) {
    match tokio::fs::remove_file(app.upload_path(id)).await {
        Err(e) if e.kind() != ErrorKind::NotFound => {
            tracing::warn!("cannot delete partial download {id}: {e}");
        }
        _ => {}
    }
}

/// A download cannot survive a restart: say so instead of showing it forever.
pub async fn fail_interrupted(app: &App) -> anyhow::Result<()> {
    for id in videos::downloading_ids(&app.db).await? {
        remove_partial(app, id).await;
        videos::mark_failed(&app.db, id, "download_interrupted").await?;
    }
    Ok(())
}
