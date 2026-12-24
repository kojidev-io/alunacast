use sqlx::{Result, SqlitePool};

use crate::now;

pub async fn count(db: &SqlitePool) -> Result<i64> {
    sqlx::query_scalar("SELECT COUNT(*) FROM users")
        .fetch_one(db)
        .await
}

pub async fn insert(db: &SqlitePool, username: &str, password_hash: &str) -> Result<i64> {
    let done =
        sqlx::query("INSERT INTO users (username, password_hash, created_at) VALUES (?, ?, ?)")
            .bind(username)
            .bind(password_hash)
            .bind(now())
            .execute(db)
            .await?;
    Ok(done.last_insert_rowid())
}

/// Returns (id, password_hash).
pub async fn find_credentials(db: &SqlitePool, username: &str) -> Result<Option<(i64, String)>> {
    sqlx::query_as("SELECT id, password_hash FROM users WHERE username = ?")
        .bind(username)
        .fetch_optional(db)
        .await
}

/// The admin as (id, username, password hash). There is only one.
pub async fn admin(db: &SqlitePool) -> Result<Option<(i64, String, String)>> {
    sqlx::query_as("SELECT id, username, password_hash FROM users ORDER BY id LIMIT 1")
        .fetch_optional(db)
        .await
}

pub async fn set_password(db: &SqlitePool, id: i64, password_hash: &str) -> Result<()> {
    sqlx::query("UPDATE users SET password_hash = ? WHERE id = ?")
        .bind(password_hash)
        .bind(id)
        .execute(db)
        .await?;
    Ok(())
}
