use axum::{
    Json,
    body::Bytes,
    extract::{Path, Query, State},
    http::{StatusCode, header},
    response::IntoResponse,
};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::{
    App,
    models::{Profile, Video},
    services::error::ServiceResult,
    services::{import, videos},
};

#[derive(Deserialize)]
pub struct NewVideo {
    title: String,
    size: i64,
    #[serde(flatten)]
    profile: Profile,
}

#[derive(Deserialize)]
pub struct Offset {
    offset: u64,
}

pub async fn list(State(app): State<App>) -> ServiceResult<Json<Vec<Video>>> {
    Ok(Json(videos::list(&app).await?))
}

pub async fn create(State(app): State<App>, Json(v): Json<NewVideo>) -> ServiceResult<Json<Value>> {
    let id = videos::create(&app, &v.title, v.size, v.profile).await?;
    Ok(Json(json!({ "id": id })))
}

pub async fn thumbnail(
    State(app): State<App>,
    Path(id): Path<i64>,
) -> ServiceResult<impl IntoResponse> {
    let jpeg = videos::thumbnail(&app, id).await?;
    Ok((
        [
            (header::CONTENT_TYPE, "image/jpeg"),
            // Ids are never reused, so a picture never changes meaning.
            (header::CACHE_CONTROL, "private, max-age=86400"),
        ],
        jpeg,
    ))
}

#[derive(Deserialize)]
pub struct Import {
    url: String,
    #[serde(flatten)]
    profile: Profile,
}

pub async fn import_drive(
    State(app): State<App>,
    Json(v): Json<Import>,
) -> ServiceResult<impl IntoResponse> {
    let id = import::start(&app, &v.url, v.profile).await?;
    Ok((StatusCode::CREATED, Json(serde_json::json!({ "id": id }))))
}

pub async fn upload_offset(
    State(app): State<App>,
    Path(id): Path<i64>,
) -> ServiceResult<Json<Value>> {
    let offset = videos::upload_offset(&app, id).await?;
    Ok(Json(json!({ "offset": offset })))
}

pub async fn upload_chunk(
    State(app): State<App>,
    Path(id): Path<i64>,
    Query(q): Query<Offset>,
    body: Bytes,
) -> ServiceResult<Json<Value>> {
    let offset = videos::append_chunk(&app, id, q.offset, &body).await?;
    Ok(Json(json!({ "offset": offset })))
}

pub async fn retry(State(app): State<App>, Path(id): Path<i64>) -> ServiceResult<StatusCode> {
    videos::retry(&app, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn delete(State(app): State<App>, Path(id): Path<i64>) -> ServiceResult<StatusCode> {
    videos::delete(&app, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
