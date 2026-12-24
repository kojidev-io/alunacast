use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use serde_json::{Value, json};

use crate::{
    App,
    services::error::ServiceResult,
    services::streams::{self, StreamInput, StreamView},
};

pub async fn list(State(app): State<App>) -> ServiceResult<Json<Vec<StreamView>>> {
    Ok(Json(streams::list(&app).await?))
}

pub async fn create(
    State(app): State<App>,
    Json(input): Json<StreamInput>,
) -> ServiceResult<Json<Value>> {
    let id = streams::create(&app, input).await?;
    Ok(Json(json!({ "id": id })))
}

pub async fn update(
    State(app): State<App>,
    Path(id): Path<i64>,
    Json(input): Json<StreamInput>,
) -> ServiceResult<StatusCode> {
    streams::update(&app, id, input).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn delete(State(app): State<App>, Path(id): Path<i64>) -> ServiceResult<StatusCode> {
    streams::delete(&app, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn start(State(app): State<App>, Path(id): Path<i64>) -> ServiceResult<StatusCode> {
    streams::start(&app, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn stop(State(app): State<App>, Path(id): Path<i64>) -> ServiceResult<StatusCode> {
    streams::stop(&app, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn logs(State(app): State<App>, Path(id): Path<i64>) -> Json<Value> {
    Json(json!({ "lines": streams::logs(&app, id) }))
}
