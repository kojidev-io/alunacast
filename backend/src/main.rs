use std::path::{Path, PathBuf};

use alunacast::{
    Inner,
    api::router,
    env_or,
    services::auth,
    workers::{media, metrics, supervisor},
};
use anyhow::{Context, Result, bail};

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(env_or("RUST_LOG", "info"))
        .init();

    let data_dir = PathBuf::from(env_or("DATA_DIR", "data"));
    match std::env::args().nth(1).as_deref() {
        None => {}
        Some("reset-password") => return reset_password(&data_dir).await,
        Some(other) => bail!("unknown command {other:?}; the only one is reset-password"),
    }
    let app = Inner::open(&data_dir).await?;

    if auth::needs_setup(&app).await.unwrap_or(false) {
        tracing::info!("SETUP TOKEN: {}", app.setup_token);
    }

    let media = tokio::spawn(media::run(app.clone()));
    let supervisor = tokio::spawn(supervisor::run(app.clone()));
    let metrics = tokio::spawn(metrics::run(app.clone()));

    let bind = env_or("BIND", "127.0.0.1:8080");
    let listener = tokio::net::TcpListener::bind(&bind)
        .await
        .with_context(|| format!("cannot listen on {bind}"))?;
    tracing::info!("listening on http://{bind}");

    let server = tokio::spawn(axum::serve(listener, router(app.clone())).into_future());
    shutdown_signal().await;
    tracing::info!("shutting down; live streams resume on next start");
    app.shutdown.cancel();
    server.abort();
    let _ = tokio::join!(media, supervisor, metrics);
    app.db.close().await;
    Ok(())
}

/// Safe to run while the server is up.
async fn reset_password(data_dir: &Path) -> Result<()> {
    // Opening would create an empty database, hiding a wrong DATA_DIR.
    if !data_dir.join("alunacast.db").exists() {
        bail!(
            "no database in {}; run this where the server runs, or set DATA_DIR",
            data_dir.display()
        );
    }
    let app = Inner::open(data_dir).await?;
    let Ok((username, password)) = auth::reset_password(&app).await else {
        bail!("could not reset: is there an admin account yet?");
    };
    app.db.close().await;
    println!("Username: {username}\nNew password: {password}");
    println!("Sign in with it, then change it from the top bar.");
    Ok(())
}

async fn shutdown_signal() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        if let Ok(mut term) = signal(SignalKind::terminate()) {
            tokio::select! {
                _ = term.recv() => {}
                _ = tokio::signal::ctrl_c() => {}
            }
            return;
        }
    }
    let _ = tokio::signal::ctrl_c().await;
}
