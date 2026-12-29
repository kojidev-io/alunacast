//! Database rows that are also returned by the API.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, sqlx::Type)]
pub enum Quality {
    #[default]
    #[serde(rename = "1080p")]
    #[sqlx(rename = "1080p")]
    P1080,
    #[serde(rename = "720p")]
    #[sqlx(rename = "720p")]
    P720,
    #[serde(rename = "480p")]
    #[sqlx(rename = "480p")]
    P480,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, sqlx::Type)]
#[serde(rename_all = "lowercase")]
#[sqlx(rename_all = "lowercase")]
pub enum Orientation {
    /// Keep the shape of the upload.
    #[default]
    Original,
    Landscape,
    Portrait,
}

/// How an upload should be prepared for streaming.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, sqlx::FromRow)]
#[serde(default)]
pub struct Profile {
    pub quality: Quality,
    pub orientation: Orientation,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct Video {
    pub id: i64,
    pub title: String,
    pub status: String,
    pub upload_size: i64,
    pub size: Option<i64>,
    pub duration: Option<f64>,
    pub width: Option<i64>,
    pub height: Option<i64>,
    pub error: Option<String>,
    pub created_at: i64,
    /// Failed, but the upload is still there to try again.
    #[sqlx(skip)]
    pub can_retry: bool,
    /// From 0 to 1 while being converted.
    #[sqlx(skip)]
    pub progress: Option<f32>,
    #[sqlx(flatten)]
    #[serde(flatten)]
    pub profile: Profile,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct Stream {
    pub id: i64,
    pub title: String,
    pub video_id: i64,
    pub video_title: String,
    pub rtmp_url: String,
    pub loop_video: bool,
    pub desired: String,
    pub start_at: Option<i64>,
    pub end_at: Option<i64>,
}
