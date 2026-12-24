use alunacast::services::auth;

use crate::common::{PASSWORD, admin, app, code};

#[tokio::test]
async fn setup_needs_the_token_a_name_and_a_long_password() {
    let (app, _dir) = app().await;
    let token = app.setup_token.clone();
    let wrong = auth::setup(&app, "admin", PASSWORD.into(), "nope").await;
    assert_eq!(code(wrong), "wrong_setup_token");
    let no_name = auth::setup(&app, "  ", PASSWORD.into(), &token).await;
    assert_eq!(code(no_name), "username_required");
    let short = auth::setup(&app, "admin", "short".into(), &token).await;
    assert_eq!(code(short), "password_too_short");
    assert!(auth::needs_setup(&app).await.unwrap());
}

#[tokio::test]
async fn there_is_only_one_admin() {
    let (app, _dir) = app().await;
    admin(&app).await;
    assert!(!auth::needs_setup(&app).await.unwrap());
    let again = auth::setup(&app, "other", PASSWORD.into(), &app.setup_token).await;
    assert_eq!(code(again), "admin_exists");
}

#[tokio::test]
async fn login_and_logout() {
    let (app, _dir) = app().await;
    admin(&app).await;
    let bad = auth::login(&app, "admin", "wrong-password".into()).await;
    assert_eq!(code(bad), "wrong_credentials");

    let token = auth::login(&app, "admin", PASSWORD.into()).await.unwrap();
    assert!(auth::session_valid(&app, Some(&token)).await.unwrap());
    auth::logout(&app, &token).await.unwrap();
    assert!(!auth::session_valid(&app, Some(&token)).await.unwrap());
    assert!(!auth::session_valid(&app, None).await.unwrap());
}

#[tokio::test]
async fn changing_the_password_signs_out_other_devices() {
    let (app, _dir) = app().await;
    let here = admin(&app).await;
    let elsewhere = auth::login(&app, "admin", PASSWORD.into()).await.unwrap();

    let wrong = auth::change_password(&app, &here, "not-it".into(), "new-password-1".into()).await;
    assert_eq!(code(wrong), "wrong_current_password");
    let short = auth::change_password(&app, &here, PASSWORD.into(), "short".into()).await;
    assert_eq!(code(short), "password_too_short");

    auth::change_password(&app, &here, PASSWORD.into(), "new-password-1".into())
        .await
        .unwrap();
    assert!(auth::session_valid(&app, Some(&here)).await.unwrap());
    assert!(!auth::session_valid(&app, Some(&elsewhere)).await.unwrap());
    assert!(auth::login(&app, "admin", PASSWORD.into()).await.is_err());
    assert!(
        auth::login(&app, "admin", "new-password-1".into())
            .await
            .is_ok()
    );
}

#[tokio::test]
async fn reset_gives_a_working_password_and_ends_every_session() {
    let (app, _dir) = app().await;
    assert_eq!(code(auth::reset_password(&app).await), "not_found");
    let old = admin(&app).await;

    let (username, password) = auth::reset_password(&app).await.unwrap();
    assert_eq!(username, "admin");
    assert!(!auth::session_valid(&app, Some(&old)).await.unwrap());
    assert!(auth::login(&app, &username, password).await.is_ok());
}
