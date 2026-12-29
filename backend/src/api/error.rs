//! The only place that decides which HTTP status an error gets.

use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;

use crate::services::error::ServiceError;

impl IntoResponse for ServiceError {
    fn into_response(self) -> Response {
        let (status, msg) = match self {
            Self::Invalid(m) => (StatusCode::BAD_REQUEST, m),
            Self::Unauthorized(m) => (StatusCode::UNAUTHORIZED, m),
            Self::Conflict(m) => (StatusCode::CONFLICT, m),
            Self::Forbidden(m) => (StatusCode::FORBIDDEN, m),
            Self::TooMany(m) => (StatusCode::TOO_MANY_REQUESTS, m),
            Self::NotFound => (StatusCode::NOT_FOUND, "not_found".into()),
            Self::OutOfSpace(m) => (StatusCode::INSUFFICIENT_STORAGE, m),
            Self::Internal(e) => {
                tracing::error!("request failed: {e:#}");
                (StatusCode::INTERNAL_SERVER_ERROR, "server_error".into())
            }
        };
        (status, Json(json!({ "error": msg }))).into_response()
    }
}
