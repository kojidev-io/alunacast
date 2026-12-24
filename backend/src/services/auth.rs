//! Single-admin auth: first-run setup token, password check, sessions.

use std::time::Duration;

use anyhow::anyhow;
use argon2::{
    Argon2, PasswordHash, PasswordHasher, PasswordVerifier,
    password_hash::{SaltString, rand_core::OsRng},
};

use crate::{
    App,
    infra::crypto::{random_token, sha256_hex},
    now,
    repositories::{sessions, users},
    services::error::{ServiceError, ServiceResult},
};

pub const SESSION_SECS: i64 = 30 * 24 * 3600;
const MIN_PASSWORD: usize = 10;

pub async fn needs_setup(app: &App) -> ServiceResult<bool> {
    Ok(users::count(&app.db).await? == 0)
}

/// Creates the admin and returns a session token.
pub async fn setup(
    app: &App,
    username: &str,
    password: String,
    setup_token: &str,
) -> ServiceResult<String> {
    let _one_at_a_time = app.login_lock.lock().await;
    if !needs_setup(app).await? {
        return Err(ServiceError::conflict("admin_exists"));
    }
    // Comparing hashes keeps timing independent of the token's content.
    if sha256_hex(setup_token.trim()) != sha256_hex(&app.setup_token) {
        tokio::time::sleep(Duration::from_secs(1)).await;
        return Err(ServiceError::unauthorized("wrong_setup_token"));
    }
    let username = username.trim();
    if username.is_empty() {
        return Err(ServiceError::invalid("username_required"));
    }
    if password.chars().count() < MIN_PASSWORD {
        return Err(ServiceError::invalid("password_too_short"));
    }
    let hash = hash_password(password).await?;
    let id = users::insert(&app.db, username, &hash).await?;
    start_session(app, id).await
}

/// Checks the password and returns a session token.
pub async fn login(app: &App, username: &str, password: String) -> ServiceResult<String> {
    // Serialising attempts plus a delay on failure caps guessing at about
    // one per second, and stops parallel argon2 runs from eating RAM.
    let _one_at_a_time = app.login_lock.lock().await;
    if let Some((id, hash)) = users::find_credentials(&app.db, username.trim()).await?
        && verify_password(password, hash).await?
    {
        return start_session(app, id).await;
    }
    tokio::time::sleep(Duration::from_secs(1)).await;
    Err(ServiceError::unauthorized("wrong_credentials"))
}

/// Changes the password of the signed-in admin and signs out every other device.
pub async fn change_password(
    app: &App,
    token: &str,
    current: String,
    new: String,
) -> ServiceResult<()> {
    let _one_at_a_time = app.login_lock.lock().await;
    let (id, _, hash) = users::admin(&app.db).await?.ok_or(ServiceError::NotFound)?;
    // Not `unauthorized`: the session is fine, so the browser must stay signed in.
    if !verify_password(current, hash).await? {
        tokio::time::sleep(Duration::from_secs(1)).await;
        return Err(ServiceError::invalid("wrong_current_password"));
    }
    if new.chars().count() < MIN_PASSWORD {
        return Err(ServiceError::invalid("password_too_short"));
    }
    users::set_password(&app.db, id, &hash_password(new).await?).await?;
    sessions::delete_all_except(&app.db, Some(&sha256_hex(token))).await?;
    Ok(())
}

/// For an admin who is locked out, run from the server's shell. Sets a random
/// password, signs out everywhere and returns (username, password).
pub async fn reset_password(app: &App) -> ServiceResult<(String, String)> {
    let (id, username, _) = users::admin(&app.db).await?.ok_or(ServiceError::NotFound)?;
    let password = random_token()[..20].to_owned();
    users::set_password(&app.db, id, &hash_password(password.clone()).await?).await?;
    sessions::delete_all_except(&app.db, None).await?;
    Ok((username, password))
}

pub async fn logout(app: &App, token: &str) -> ServiceResult<()> {
    Ok(sessions::delete(&app.db, &sha256_hex(token)).await?)
}

pub async fn session_valid(app: &App, token: Option<&str>) -> ServiceResult<bool> {
    match token {
        Some(token) => Ok(sessions::is_valid(&app.db, &sha256_hex(token)).await?),
        None => Ok(false),
    }
}

async fn start_session(app: &App, user_id: i64) -> ServiceResult<String> {
    let token = random_token();
    sessions::delete_expired(&app.db).await?;
    sessions::insert(&app.db, &sha256_hex(&token), user_id, now() + SESSION_SECS).await?;
    Ok(token)
}

async fn hash_password(password: String) -> anyhow::Result<String> {
    tokio::task::spawn_blocking(move || {
        Argon2::default()
            .hash_password(password.as_bytes(), &SaltString::generate(&mut OsRng))
            .map(|h| h.to_string())
            .map_err(|e| anyhow!("hash password: {e}"))
    })
    .await?
}

async fn verify_password(password: String, hash: String) -> anyhow::Result<bool> {
    tokio::task::spawn_blocking(move || {
        let parsed = PasswordHash::new(&hash).map_err(|e| anyhow!("stored hash: {e}"))?;
        Ok(Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok())
    })
    .await?
}
