//! Shared application state.

use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::SystemTime,
};

use anyhow::{Context, Result};

use sqlx::SqlitePool;
use tokio::sync::{Mutex, Notify};
use tokio_util::sync::CancellationToken;

use crate::{
    infra::{crypto, db, telegram::Telegram},
    services::throttle::Throttle,
    workers::{metrics, supervisor},
};

pub struct Inner {
    pub started_at: i64,
    pub db: SqlitePool,
    pub data_dir: PathBuf,
    pub cipher: crypto::Cipher,
    pub setup_token: String,
    pub login_lock: Mutex<()>,
    pub login_failures: Throttle,
    /// Video being converted and how far along it is, from 0 to 1.
    pub converting: std::sync::Mutex<Option<(i64, f32)>>,
    /// Serialises upload writes and video deletion.
    pub upload_lock: Mutex<()>,
    pub media_wake: Notify,
    pub supervisor: supervisor::Supervisor,
    /// Where stream alerts go, if set up.
    pub telegram: Option<Telegram>,
    pub metrics: metrics::History,
    pub shutdown: CancellationToken,
}

pub type App = Arc<Inner>;

pub fn now() -> i64 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}

pub fn env_or(name: &str, default: &str) -> String {
    std::env::var(name)
        .ok()
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| default.to_owned())
}

impl Inner {
    /// Creates the data folders, opens the database and loads the secret key.
    pub async fn open(data_dir: &Path) -> Result<App> {
        for sub in ["uploads", "videos", "logs"] {
            let dir = data_dir.join(sub);
            std::fs::create_dir_all(&dir)
                .with_context(|| format!("cannot create {}", dir.display()))?;
        }
        Ok(Arc::new(Self {
            started_at: now(),
            db: db::open(data_dir).await?,
            cipher: crypto::Cipher::load_or_create(&data_dir.join("secret.key"))?,
            data_dir: data_dir.to_owned(),
            setup_token: crypto::random_token(),
            login_lock: Mutex::default(),
            login_failures: Throttle::default(),
            converting: Default::default(),
            upload_lock: Mutex::default(),
            media_wake: Notify::new(),
            supervisor: supervisor::Supervisor::new(data_dir.join("logs")),
            telegram: Telegram::from_env(),
            metrics: metrics::History::default(),
            shutdown: CancellationToken::new(),
        }))
    }

    pub fn upload_path(&self, id: i64) -> PathBuf {
        self.data_dir.join("uploads").join(id.to_string())
    }
    pub fn thumbnail_path(&self, id: i64) -> PathBuf {
        self.data_dir.join("videos").join(format!("{id}.jpg"))
    }
    pub fn video_path(&self, id: i64) -> PathBuf {
        self.data_dir.join("videos").join(format!("{id}.mp4"))
    }
}
