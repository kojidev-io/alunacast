//! Stream rules: validation, and changing what should be running.

use serde::{Deserialize, Serialize};

use crate::{
    App,
    models::Stream,
    now,
    repositories::{streams, videos},
    services::error::{ServiceError, ServiceResult},
    workers::supervisor::Runtime,
};

#[derive(Serialize)]
pub struct StreamView {
    #[serde(flatten)]
    stream: Stream,
    /// Null when no task is running for this stream.
    runtime: Option<Runtime>,
}

#[derive(Deserialize)]
pub struct StreamInput {
    title: String,
    video_id: i64,
    rtmp_url: String,
    /// Empty on update means "keep the current key".
    #[serde(default)]
    stream_key: String,
    loop_video: bool,
    start_at: Option<i64>,
    end_at: Option<i64>,
}

impl StreamInput {
    /// Trims the input and rejects what FFmpeg must never receive.
    pub fn validate(&mut self) -> ServiceResult<()> {
        self.title = self.title.trim().to_owned();
        self.rtmp_url = self.rtmp_url.trim().trim_end_matches('/').to_owned();
        self.stream_key = self.stream_key.trim().to_owned();
        if self.title.is_empty() {
            return Err(ServiceError::invalid("title_required"));
        }
        let host = self
            .rtmp_url
            .strip_prefix("rtmp://")
            .or_else(|| self.rtmp_url.strip_prefix("rtmps://"));
        if host.is_none_or(str::is_empty) {
            return Err(ServiceError::invalid("invalid_rtmp_url"));
        }
        let unsafe_char = |c: char| c.is_whitespace() || c.is_control();
        if self.rtmp_url.contains(unsafe_char) || self.stream_key.contains(unsafe_char) {
            return Err(ServiceError::invalid("spaces_not_allowed"));
        }
        if let Some(end) = self.end_at
            && end <= self.start_at.unwrap_or_else(now)
        {
            return Err(ServiceError::invalid("end_before_start"));
        }
        Ok(())
    }

    fn fields(&self) -> streams::Fields<'_> {
        streams::Fields {
            title: &self.title,
            video_id: self.video_id,
            rtmp_url: &self.rtmp_url,
            loop_video: self.loop_video,
            desired: if self.start_at.is_some() {
                "scheduled"
            } else {
                "stopped"
            },
            start_at: self.start_at,
            end_at: self.end_at,
        }
    }
}

pub async fn list(app: &App) -> ServiceResult<Vec<StreamView>> {
    let rows = streams::list(&app.db).await?;
    Ok(rows
        .into_iter()
        .map(|stream| StreamView {
            runtime: app.supervisor.runtime(stream.id),
            stream,
        })
        .collect())
}

async fn require_ready_video(app: &App, id: i64) -> ServiceResult<()> {
    match videos::status(&app.db, id).await?.as_deref() {
        Some("ready") => Ok(()),
        Some(_) => Err(ServiceError::invalid("video_not_ready")),
        None => Err(ServiceError::invalid("video_not_found")),
    }
}

/// Editing or deleting is only allowed while nothing is running.
fn require_idle(app: &App, id: i64) -> ServiceResult<()> {
    if app.supervisor.is_running(id) {
        return Err(ServiceError::conflict("stop_stream_first"));
    }
    Ok(())
}

pub async fn create(app: &App, mut input: StreamInput) -> ServiceResult<i64> {
    input.validate()?;
    if input.stream_key.is_empty() {
        return Err(ServiceError::invalid("stream_key_required"));
    }
    require_ready_video(app, input.video_id).await?;
    let key = app.cipher.encrypt(&input.stream_key)?;
    let id = streams::insert(&app.db, input.fields(), &key).await?;
    app.supervisor.wake();
    Ok(id)
}

pub async fn update(app: &App, id: i64, mut input: StreamInput) -> ServiceResult<()> {
    input.validate()?;
    require_idle(app, id)?;
    require_ready_video(app, input.video_id).await?;
    let key = match input.stream_key.as_str() {
        "" => None,
        k => Some(app.cipher.encrypt(k)?),
    };
    if !streams::update_unless_live(&app.db, id, input.fields(), key).await? {
        return Err(ServiceError::conflict("stream_busy_or_gone"));
    }
    app.supervisor.wake();
    Ok(())
}

pub async fn delete(app: &App, id: i64) -> ServiceResult<()> {
    require_idle(app, id)?;
    if !streams::delete_unless_live(&app.db, id).await? {
        return Err(ServiceError::conflict("stream_busy_or_gone"));
    }
    app.supervisor.forget(id);
    Ok(())
}

pub async fn start(app: &App, id: i64) -> ServiceResult<()> {
    if !streams::set_live(&app.db, id).await? {
        return Err(ServiceError::NotFound);
    }
    app.supervisor.wake();
    Ok(())
}

pub async fn stop(app: &App, id: i64) -> ServiceResult<()> {
    if !streams::set_stopped(&app.db, id).await? {
        return Err(ServiceError::NotFound);
    }
    app.supervisor.wake();
    Ok(())
}

pub fn logs(app: &App, id: i64) -> Vec<String> {
    app.supervisor.logs(id)
}
