use alunacast::{App, api::router, services::error::ServiceError};
use axum::{
    body::{Body, to_bytes},
    http::{Request, header},
    response::{IntoResponse, Response},
};
use serde_json::{Value, json};
use tower::ServiceExt;

use crate::common::{PASSWORD, admin, app};

async fn send(app: &App, method: &str, path: &str, cookie: &str, body: Value) -> Response {
    let request = Request::builder()
        .method(method)
        .uri(path)
        .header(header::COOKIE, cookie)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    router(app.clone()).oneshot(request).await.unwrap()
}

async fn body(response: Response) -> Value {
    let bytes = to_bytes(response.into_body(), 1 << 20).await.unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

#[tokio::test]
async fn private_routes_need_a_session() {
    let (app, _dir) = app().await;
    for path in ["/api/streams", "/api/videos", "/api/system"] {
        let response = send(&app, "GET", path, "", Value::Null).await;
        assert_eq!(response.status(), 401, "{path}");
        assert_eq!(body(response).await["error"], "login_required");
    }
}

#[tokio::test]
async fn setup_sets_a_strict_cookie_that_opens_the_api() {
    let (app, _dir) = app().await;
    let credentials = json!({
        "username": "admin", "password": PASSWORD, "setup_token": app.setup_token,
    });
    let response = send(&app, "POST", "/api/auth/setup", "", credentials).await;
    assert_eq!(response.status(), 204);
    let cookie = response.headers()[header::SET_COOKIE].to_str().unwrap();
    assert!(cookie.contains("HttpOnly") && cookie.contains("SameSite=Strict"));
    let session = cookie.split(';').next().unwrap();

    let videos = send(&app, "GET", "/api/videos", session, Value::Null).await;
    assert_eq!(videos.status(), 200);
    assert_eq!(body(videos).await, json!([]));
}

#[tokio::test]
async fn health_unknown_routes_and_logout() {
    let (app, _dir) = app().await;
    let session = format!("alunacast_session={}", admin(&app).await);
    let health = send(&app, "GET", "/healthz", "", Value::Null).await;
    assert_eq!(health.status(), 200);
    let unknown = send(&app, "GET", "/api/nope", &session, Value::Null).await;
    assert_eq!(unknown.status(), 404);

    let out = send(&app, "POST", "/api/auth/logout", &session, Value::Null).await;
    assert_eq!(out.status(), 204);
    let after = send(&app, "GET", "/api/videos", &session, Value::Null).await;
    assert_eq!(after.status(), 401);
}

#[test]
fn each_error_has_its_status() {
    let cases = [
        (ServiceError::invalid("x"), 400),
        (ServiceError::unauthorized("x"), 401),
        (ServiceError::NotFound, 404),
        (ServiceError::conflict("x"), 409),
        (ServiceError::out_of_space("x"), 507),
        (ServiceError::from(std::fmt::Error), 500),
    ];
    for (error, status) in cases {
        assert_eq!(error.into_response().status().as_u16(), status);
    }
}

#[tokio::test]
async fn password_change_needs_a_session() {
    let (app, _dir) = app().await;
    let session = format!("alunacast_session={}", admin(&app).await);
    let change = json!({ "current_password": PASSWORD, "new_password": "new-password-1" });

    let anonymous = send(&app, "PUT", "/api/password", "", change.clone()).await;
    assert_eq!(anonymous.status(), 401);
    let signed_in = send(&app, "PUT", "/api/password", &session, change).await;
    assert_eq!(signed_in.status(), 204);
}

#[tokio::test]
async fn development_root_shows_health_not_the_web_app() {
    let (app, _dir) = app().await;
    let page = send(&app, "GET", "/", "", Value::Null).await;
    assert_eq!(page.status(), 200);
    let bytes = to_bytes(page.into_body(), 1 << 20).await.unwrap();
    assert!(String::from_utf8_lossy(&bytes).contains("Alunacast backend"));

    let report = body(send(&app, "GET", "/health", "", Value::Null).await).await;
    assert_eq!(report["database"], true);
    assert_eq!(report["streams_total"], 0);
}

#[tokio::test]
async fn writes_from_another_site_are_refused_and_headers_are_strict() {
    let (app, _dir) = app().await;
    let session = format!("alunacast_session={}", admin(&app).await);
    let from = |site: &'static str, method: &'static str| {
        let request = Request::builder()
            .method(method)
            .uri("/api/videos")
            .header(header::COOKIE, &session)
            .header(header::CONTENT_TYPE, "application/json")
            .header("sec-fetch-site", site)
            .header("x-forwarded-proto", "https")
            .body(Body::from(r#"{"title":"t","size":1}"#))
            .unwrap();
        router(app.clone()).oneshot(request)
    };
    for site in ["same-site", "cross-site"] {
        let refused = from(site, "POST").await.unwrap();
        assert_eq!(refused.status(), 403, "{site}");
        assert_eq!(body(refused).await["error"], "cross_site_request");
    }
    assert_eq!(from("same-origin", "POST").await.unwrap().status(), 200);

    let read = from("cross-site", "GET").await.unwrap();
    assert_eq!(read.status(), 200);
    let headers = read.headers();
    assert!(
        headers[header::CONTENT_SECURITY_POLICY]
            .to_str()
            .unwrap()
            .contains("frame-ancestors 'none'")
    );
    assert_eq!(headers[header::X_CONTENT_TYPE_OPTIONS], "nosniff");
    assert_eq!(headers[header::REFERRER_POLICY], "no-referrer");
    assert!(headers.contains_key(header::STRICT_TRANSPORT_SECURITY));
}
