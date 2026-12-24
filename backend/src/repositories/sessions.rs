use sqlx::{Result, SqlitePool};

use crate::now;

pub async fn insert(
    db: &SqlitePool,
    token_hash: &str,
    user_id: i64,
    expires_at: i64,
) -> Result<()> {
    sqlx::query("INSERT INTO sessions (token_hash, user_id, expires_at) VALUES (?, ?, ?)")
        .bind(token_hash)
        .bind(user_id)
        .bind(expires_at)
        .execute(db)
        .await?;
    Ok(())
}

pub async fn is_valid(db: &SqlitePool, token_hash: &str) -> Result<bool> {
    let found: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM sessions WHERE token_hash = ? AND expires_at > ?")
            .bind(token_hash)
            .bind(now())
            .fetch_one(db)
            .await?;
    Ok(found > 0)
}

pub async fn delete(db: &SqlitePool, token_hash: &str) -> Result<()> {
    sqlx::query("DELETE FROM sessions WHERE token_hash = ?")
        .bind(token_hash)
        .execute(db)
        .await?;
    Ok(())
}

pub async fn delete_expired(db: &SqlitePool) -> Result<()> {
    sqlx::query("DELETE FROM sessions WHERE expires_at < ?")
        .bind(now())
        .execute(db)
        .await?;
    Ok(())
}

/// Signs out everywhere, except the session with `keep_hash` if there is one.
pub async fn delete_all_except(db: &SqlitePool, keep_hash: Option<&str>) -> Result<()> {
    sqlx::query("DELETE FROM sessions WHERE token_hash != ?")
        .bind(keep_hash.unwrap_or_default())
        .execute(db)
        .await?;
    Ok(())
}
