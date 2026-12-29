//! Controllers: routes, request parsing and responses. Rules live in `services`.

// Release builds carry the web app inside the binary. In development it is served
// by Vite, and `/` shows the state of the server instead.
#[cfg(not(debug_assertions))]
mod assets;
mod auth;
#[cfg(debug_assertions)]
mod dev;
// Only release builds embed the web app.
#[cfg(debug_assertions)]
use {mime_guess as _, rust_embed as _};
mod error;
mod guard;
mod streams;
mod system;
mod videos;

use axum::{
    Router,
    extract::DefaultBodyLimit,
    middleware,
    routing::{get, post, put},
};

use crate::{
    App,
    services::{error::ServiceError, videos::MAX_CHUNK},
};

pub fn router(app: App) -> Router {
    let private = Router::new()
        .route("/system", get(system::system))
        .route("/password", put(auth::change_password))
        .route("/videos", get(videos::list).post(videos::create))
        .route("/videos/import", post(videos::import_drive))
        .route("/videos/{id}", axum::routing::delete(videos::delete))
        .route("/videos/{id}/thumbnail", get(videos::thumbnail))
        .route("/videos/{id}/retry", post(videos::retry))
        .route(
            "/videos/{id}/content",
            get(videos::upload_offset)
                .patch(videos::upload_chunk)
                .layer(DefaultBodyLimit::max(MAX_CHUNK)),
        )
        .route("/streams", get(streams::list).post(streams::create))
        .route(
            "/streams/{id}",
            put(streams::update).delete(streams::delete),
        )
        .route("/streams/{id}/start", post(streams::start))
        .route("/streams/{id}/stop", post(streams::stop))
        .route("/streams/{id}/logs", get(streams::logs))
        .route_layer(middleware::from_fn_with_state(app.clone(), auth::require));

    let api = Router::new()
        .route("/auth", get(auth::status))
        .route("/auth/setup", post(auth::setup))
        .route("/auth/login", post(auth::login))
        .route("/auth/logout", post(auth::logout))
        .merge(private)
        .fallback(|| async { ServiceError::NotFound });

    let router = Router::new()
        .route("/healthz", get(|| async { "ok" }))
        .nest("/api", api);

    #[cfg(debug_assertions)]
    let router = router
        .route("/", get(dev::page))
        .route("/health", get(dev::health));
    #[cfg(not(debug_assertions))]
    let router = router.fallback(assets::serve);

    router
        .layer(middleware::from_fn(guard::apply))
        .with_state(app)
}
