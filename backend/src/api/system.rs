use axum::{Json, extract::State};
use serde_json::{Value, json};

use crate::{App, services::error::ServiceResult};

pub async fn system(State(app): State<App>) -> ServiceResult<Json<Value>> {
    Ok(Json(json!({
        "disk_free": fs4::available_space(&app.data_dir)?,
        "disk_total": fs4::total_space(&app.data_dir)?,
        "load": app.metrics.snapshot(),
    })))
}
