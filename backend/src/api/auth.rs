use axum::{
    Json,
    extract::{Request, State},
    http::{HeaderMap, StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};
use serde::Deserialize;
use serde_json::json;

use crate::{
    App,
    services::auth::{self, SESSION_SECS},
    services::error::{ServiceError, ServiceResult},
};

const COOKIE: &str = "alunacast_session";

#[derive(Deserialize)]
pub struct Credentials {
    username: String,
    password: String,
    #[serde(default)]
    setup_token: String,
}

pub async fn status(State(app): State<App>, headers: HeaderMap) -> ServiceResult<Response> {
    Ok(Json(json!({
        "needs_setup": auth::needs_setup(&app).await?,
        "logged_in": auth::session_valid(&app, session_token(&headers)).await?,
        "version": env!("CARGO_PKG_VERSION"),
    }))
    .into_response())
}

pub async fn setup(
    State(app): State<App>,
    headers: HeaderMap,
    Json(c): Json<Credentials>,
) -> ServiceResult<Response> {
    let token = auth::setup(&app, &c.username, c.password, &c.setup_token).await?;
    Ok(signed_in(&headers, &token))
}

pub async fn login(
    State(app): State<App>,
    headers: HeaderMap,
    Json(c): Json<Credentials>,
) -> ServiceResult<Response> {
    // Set by nginx; see the site in the README.
    let address = headers.get("x-real-ip").and_then(|v| v.to_str().ok());
    let token = auth::login(&app, &c.username, c.password, address).await?;
    Ok(signed_in(&headers, &token))
}

pub async fn logout(State(app): State<App>, headers: HeaderMap) -> ServiceResult<Response> {
    if let Some(token) = session_token(&headers) {
        auth::logout(&app, token).await?;
    }
    let cookie = format!("{COOKIE}=; Path=/; HttpOnly; SameSite=Strict; Max-Age=0");
    Ok((StatusCode::NO_CONTENT, [(header::SET_COOKIE, cookie)]).into_response())
}

#[derive(Deserialize)]
pub struct PasswordChange {
    current_password: String,
    new_password: String,
}

pub async fn change_password(
    State(app): State<App>,
    headers: HeaderMap,
    Json(c): Json<PasswordChange>,
) -> ServiceResult<StatusCode> {
    // `require` has already checked that the session is valid.
    let token = session_token(&headers).unwrap_or_default();
    auth::change_password(&app, token, c.current_password, c.new_password).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Middleware for every route that needs a login.
pub async fn require(State(app): State<App>, req: Request, next: Next) -> ServiceResult<Response> {
    if !auth::session_valid(&app, session_token(req.headers())).await? {
        return Err(ServiceError::unauthorized("login_required"));
    }
    Ok(next.run(req).await)
}

fn signed_in(headers: &HeaderMap, token: &str) -> Response {
    let https = headers
        .get("x-forwarded-proto")
        .is_some_and(|v| v.as_bytes() == b"https");
    let secure = if https { "; Secure" } else { "" };
    let cookie = format!(
        "{COOKIE}={token}; Path=/; HttpOnly; SameSite=Strict; Max-Age={SESSION_SECS}{secure}"
    );
    (StatusCode::NO_CONTENT, [(header::SET_COOKIE, cookie)]).into_response()
}

fn session_token(headers: &HeaderMap) -> Option<&str> {
    headers
        .get(header::COOKIE)?
        .to_str()
        .ok()?
        .split(';')
        .find_map(|c| c.trim().strip_prefix(COOKIE)?.strip_prefix('='))
}
