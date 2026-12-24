use std::path::Path;

use anyhow::Result;
use sqlx::{
    SqlitePool,
    sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous},
};

static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!();

pub async fn open(data_dir: &Path) -> Result<SqlitePool> {
    let opts = SqliteConnectOptions::new()
        .filename(data_dir.join("alunacast.db"))
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal)
        .synchronous(SqliteSynchronous::Normal)
        .foreign_keys(true)
        .busy_timeout(std::time::Duration::from_secs(10));
    let pool = SqlitePoolOptions::new()
        .max_connections(4)
        .connect_with(opts)
        .await?;

    backup_before_migration(&pool, data_dir).await?;
    MIGRATOR.run(&pool).await?;
    Ok(pool)
}

/// Snapshots an existing database if this version is about to change its schema.
async fn backup_before_migration(pool: &SqlitePool, data_dir: &Path) -> Result<()> {
    let has_history: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM sqlite_master WHERE name = '_sqlx_migrations'")
            .fetch_one(pool)
            .await?;
    if has_history == 0 {
        return Ok(());
    }
    let applied: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM _sqlx_migrations")
        .fetch_one(pool)
        .await?;
    if applied as usize >= MIGRATOR.iter().count() {
        return Ok(());
    }
    let dir = data_dir.join("backups");
    std::fs::create_dir_all(&dir)?;
    let file = dir.join(format!("schema-{applied}-{}.db", crate::now()));
    sqlx::query("VACUUM INTO ?")
        .bind(file.to_string_lossy().into_owned())
        .execute(pool)
        .await?;
    tracing::info!("database backed up to {}", file.display());
    Ok(())
}
