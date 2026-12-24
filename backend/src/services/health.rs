//! What the development status page reports.

use std::process::Stdio;

use serde::Serialize;
use tokio::process::Command;

use crate::{
    App, env_or, now,
    repositories::{streams, videos},
    services::error::ServiceResult,
};

/// Uploads are refused below this.
pub const MIN_FREE_DISK: u64 = 1024 * 1024 * 1024;

#[derive(Serialize)]
pub struct Report {
    pub version: &'static str,
    pub uptime_seconds: i64,
    pub database: bool,
    /// First line of `-version`, or null when it cannot run.
    pub ffmpeg: Option<String>,
    pub ffprobe: Option<String>,
    pub disk_free: u64,
    pub disk_total: u64,
    pub streams_total: usize,
    pub streams_running: usize,
    pub streams_failing: usize,
    pub videos_ready: usize,
    pub videos_waiting: usize,
    pub videos_failed: usize,
}

impl Report {
    /// Whether the server can do its job. A single failed video does not count.
    pub fn healthy(&self) -> bool {
        self.database
            && self.ffmpeg.is_some()
            && self.ffprobe.is_some()
            && self.disk_free >= MIN_FREE_DISK
            && self.streams_failing == 0
    }
}

async fn version_of(program: String) -> Option<String> {
    let out = Command::new(program)
        .arg("-version")
        .stdin(Stdio::null())
        .kill_on_drop(true)
        .output()
        .await
        .ok()?;
    if !out.status.success() {
        return None;
    }
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .next()
        .map(str::to_owned)
}

pub async fn check(app: &App) -> ServiceResult<Report> {
    let (ffmpeg, ffprobe) = tokio::join!(
        version_of(env_or("FFMPEG", "ffmpeg")),
        version_of(env_or("FFPROBE", "ffprobe"))
    );
    let videos = videos::list(&app.db).await;
    let streams = streams::list(&app.db).await;
    let database = videos.is_ok() && streams.is_ok();
    let (videos, streams) = (videos.unwrap_or_default(), streams.unwrap_or_default());
    let states: Vec<&str> = streams
        .iter()
        .filter_map(|s| app.supervisor.runtime(s.id))
        .map(|r| r.state)
        .collect();
    let count = |wanted: &[&str]| {
        videos
            .iter()
            .filter(|v| wanted.contains(&v.status.as_str()))
            .count()
    };
    Ok(Report {
        version: env!("CARGO_PKG_VERSION"),
        uptime_seconds: now() - app.started_at,
        database,
        ffmpeg,
        ffprobe,
        disk_free: fs4::available_space(&app.data_dir)?,
        disk_total: fs4::total_space(&app.data_dir)?,
        streams_total: streams.len(),
        streams_running: states.len(),
        streams_failing: states.iter().filter(|s| **s == "retrying").count(),
        videos_ready: count(&["ready"]),
        videos_waiting: count(&["queued", "processing"]),
        videos_failed: count(&["failed"]),
    })
}
