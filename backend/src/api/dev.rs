//! Development only: what `cargo run` shows instead of the web app.

use axum::{
    Json,
    extract::State,
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};

use crate::{
    App,
    services::{
        error::ServiceResult,
        health::{self, Report},
    },
};

pub async fn health(State(app): State<App>) -> ServiceResult<Response> {
    let report = health::check(&app).await?;
    let status = if report.healthy() {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };
    Ok((status, Json(report)).into_response())
}

pub async fn page(State(app): State<App>) -> ServiceResult<Html<String>> {
    Ok(Html(render(&health::check(&app).await?)))
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;")
}

fn row(name: &str, ok: bool, detail: &str) -> String {
    let (class, mark) = if ok { ("ok", "OK") } else { ("bad", "PROBLEM") };
    format!(
        "<tr><th>{name}</th><td><b class={class}>{mark}</b></td><td>{}</td></tr>",
        escape(detail)
    )
}

fn render(r: &Report) -> String {
    let tool = |name, version: &Option<String>| match version {
        Some(v) => row(name, true, v),
        None => row(
            name,
            false,
            "not found: install it or set the environment variable",
        ),
    };
    let rows = [
        row("Database", r.database, "SQLite"),
        tool("FFmpeg", &r.ffmpeg),
        tool("FFprobe", &r.ffprobe),
        row(
            "Disk",
            r.disk_free >= health::MIN_FREE_DISK,
            &format!(
                "{:.1} GB free of {:.1} GB",
                r.disk_free as f64 / 1e9,
                r.disk_total as f64 / 1e9
            ),
        ),
        row(
            "Streams",
            r.streams_failing == 0,
            &format!(
                "{} running, {} reconnecting, {} total",
                r.streams_running, r.streams_failing, r.streams_total
            ),
        ),
        row(
            "Videos",
            r.videos_failed == 0,
            &format!(
                "{} ready, {} waiting, {} failed",
                r.videos_ready, r.videos_waiting, r.videos_failed
            ),
        ),
    ]
    .concat();
    let (class, summary) = if r.healthy() {
        ("ok", "Healthy")
    } else {
        ("bad", "Needs attention")
    };
    format!(
        "<!doctype html><meta charset=utf-8><meta http-equiv=refresh content=5>\
<meta name=viewport content='width=device-width'><title>Alunacast backend</title>\
<style>:root{{color-scheme:light dark}}body{{font:15px/1.6 system-ui;max-width:720px;margin:48px auto;padding:0 16px}}\
table{{width:100%;border-collapse:collapse}}th,td{{text-align:left;padding:10px 8px;border-bottom:1px solid #8884;vertical-align:top}}\
.ok{{color:#16a34a}}.bad{{color:#dc2626}}</style>\
<h1>Alunacast backend <small>v{}</small></h1>\
<p><b class={class}>{summary}</b> · up {}</p><table>{rows}</table>\
<p>This is the development server: the web app runs separately with <code>npm run dev</code> in <code>web/</code>, \
at <a href=http://localhost:5173>localhost:5173</a>.</p><p>Same data as JSON: <a href=/health>/health</a></p>",
        r.version,
        uptime(r.uptime_seconds),
    )
}

fn uptime(seconds: i64) -> String {
    format!(
        "{}h {}m {}s",
        seconds / 3600,
        seconds / 60 % 60,
        seconds % 60
    )
}
