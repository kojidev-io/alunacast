use alunacast::{App, Inner, repositories::videos, services};
use tempfile::TempDir;

pub const PASSWORD: &str = "password-123";

/// An app on an empty data folder. Keep the `TempDir` alive as long as the app.
pub async fn app() -> (App, TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let app = Inner::open(dir.path()).await.unwrap();
    (app, dir)
}

/// Creates the admin and returns its session token.
pub async fn admin(app: &App) -> String {
    services::auth::setup(app, "admin", PASSWORD.into(), &app.setup_token)
        .await
        .unwrap()
}

/// A video that looks as if the media worker had finished it.
pub async fn ready_video(app: &App) -> i64 {
    let id = videos::insert_uploading(&app.db, "clip", 10, Default::default())
        .await
        .unwrap();
    videos::mark_ready(&app.db, id, 10, 1.0, 1280, 720)
        .await
        .unwrap();
    id
}

/// The message code of a service error that was expected.
pub fn code<T>(result: services::error::ServiceResult<T>) -> String {
    use services::error::ServiceError as E;
    match result.err().expect("expected an error") {
        E::Invalid(c)
        | E::Unauthorized(c)
        | E::Conflict(c)
        | E::Forbidden(c)
        | E::TooMany(c)
        | E::OutOfSpace(c) => c,
        E::NotFound => "not_found".into(),
        E::Internal(e) => panic!("internal error: {e:#}"),
    }
}
