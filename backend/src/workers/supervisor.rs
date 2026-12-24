//! Keeps one FFmpeg process alive for every stream whose `desired` is 'live'.
//!
//! The database holds intent only; what is really running lives in memory.
//! After a crash or restart the first reconcile simply starts everything again.

use std::{
    collections::{HashMap, VecDeque},
    process::Stdio,
    sync::{Arc, Mutex, MutexGuard},
    time::Duration,
};

use anyhow::{Context, Result};
use serde::Serialize;
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    process::{Child, Command},
    sync::Notify,
    task::JoinHandle,
    time::Instant,
};
use tokio_util::sync::CancellationToken;

use crate::{App, env_or, now, repositories::streams};

const TICK: Duration = Duration::from_secs(5);
/// No output progress for this long means the connection hangs.
const STALL: Duration = Duration::from_secs(30);
/// A run at least this long resets the retry delay.
const HEALTHY: Duration = Duration::from_secs(60);
const MAX_LOG: usize = 200;

#[derive(Clone, Serialize)]
pub struct Runtime {
    /// connecting | live | retrying | stopping
    pub state: &'static str,
    /// When the current state began.
    pub since: i64,
    pub reconnects: u32,
    pub last_error: Option<String>,
}

struct Task {
    cancel: CancellationToken,
    handle: JoinHandle<()>,
    runtime: Runtime,
}

#[derive(Default)]
struct State {
    tasks: HashMap<i64, Task>,
    logs: HashMap<i64, VecDeque<String>>,
}

#[derive(Default)]
pub struct Supervisor {
    state: Mutex<State>,
    notify: Notify,
}

impl Supervisor {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }
    pub fn wake(&self) {
        self.notify.notify_one();
    }
    pub fn is_running(&self, id: i64) -> bool {
        self.lock().tasks.contains_key(&id)
    }
    pub fn runtime(&self, id: i64) -> Option<Runtime> {
        self.lock().tasks.get(&id).map(|t| t.runtime.clone())
    }
    pub fn logs(&self, id: i64) -> Vec<String> {
        let state = self.lock();
        state.logs.get(&id).into_iter().flatten().cloned().collect()
    }
    pub fn forget(&self, id: i64) {
        self.lock().logs.remove(&id);
    }

    fn log(&self, id: i64, line: &str) {
        let mut state = self.lock();
        let lines = state.logs.entry(id).or_default();
        if lines.len() >= MAX_LOG {
            lines.pop_front();
        }
        lines.push_back(format!("{} {line}", now()));
    }

    fn update(&self, id: i64, change: impl FnOnce(&mut Runtime)) {
        if let Some(task) = self.lock().tasks.get_mut(&id) {
            let before = task.runtime.state;
            change(&mut task.runtime);
            if task.runtime.state != before {
                task.runtime.since = now();
            }
        }
    }
}

pub async fn run(app: App) {
    while !app.shutdown.is_cancelled() {
        if let Err(e) = reconcile(&app).await {
            tracing::error!("supervisor: {e:#}");
        }
        tokio::select! {
            _ = app.shutdown.cancelled() => {}
            _ = app.supervisor.notify.notified() => {}
            _ = tokio::time::sleep(TICK) => {}
        }
    }
    // Close every stream cleanly but leave `desired` alone, so they resume.
    let tasks: Vec<Task> = {
        let mut state = app.supervisor.lock();
        state.tasks.drain().map(|(_, t)| t).collect()
    };
    for task in &tasks {
        task.cancel.cancel();
    }
    for task in tasks {
        let _ = task.handle.await;
    }
}

async fn reconcile(app: &App) -> Result<()> {
    let time = now();
    streams::stop_ended(&app.db, time).await?;
    streams::start_due(&app.db, time).await?;
    let wanted = streams::live_ids(&app.db).await?;

    let mut state = app.supervisor.lock();
    state.tasks.retain(|_, t| !t.handle.is_finished());
    for (id, task) in &mut state.tasks {
        if !wanted.contains(id) && !task.cancel.is_cancelled() {
            task.cancel.cancel();
            task.runtime.state = "stopping";
            task.runtime.since = time;
        }
    }
    for id in wanted {
        // A task that is still stopping gets replaced once it has finished.
        state.tasks.entry(id).or_insert_with(|| {
            let cancel = CancellationToken::new();
            Task {
                handle: tokio::spawn(keep_alive(app.clone(), id, cancel.clone())),
                cancel,
                runtime: Runtime {
                    state: "connecting",
                    since: time,
                    reconnects: 0,
                    last_error: None,
                },
            }
        });
    }
    Ok(())
}

enum Outcome {
    Cancelled,
    /// A non-looping video played to its end.
    Finished,
    Failed(String),
}

async fn keep_alive(app: App, id: i64, cancel: CancellationToken) {
    let sup = &app.supervisor;
    let mut failures = 0;
    loop {
        let started = Instant::now();
        let error = match stream_once(&app, id, &cancel).await {
            Ok(Outcome::Cancelled) => break,
            Ok(Outcome::Finished) => {
                sup.log(id, "Video finished");
                match streams::finish_live(&app.db, id).await {
                    Ok(_) => break,
                    Err(e) => format!("database: {e}"),
                }
            }
            Ok(Outcome::Failed(e)) => e,
            Err(e) => format!("{e:#}"),
        };
        if started.elapsed() >= HEALTHY {
            failures = 0;
        }
        let delay = retry_delay(failures);
        failures += 1;
        sup.log(
            id,
            &format!(
                "Disconnected: {error}. Retrying in {} seconds",
                delay.as_secs()
            ),
        );
        tracing::warn!("stream {id} dropped: {error}");
        sup.update(id, |r| {
            if r.state != "stopping" {
                r.state = "retrying";
            }
            r.reconnects += 1;
            r.last_error = Some(error);
        });
        tokio::select! {
            _ = cancel.cancelled() => break,
            _ = tokio::time::sleep(delay) => {}
        }
    }
    sup.log(id, "Stream stopped");
    // Lets the reconcile loop notice that this task is over.
    sup.wake();
}

/// 2s, 4s, 8s ... up to 60s, and never gives up: the user wants this live.
pub fn retry_delay(failures: u32) -> Duration {
    Duration::from_secs((2u64 << failures.min(5)).min(60))
}

async fn stream_once(app: &App, id: i64, cancel: &CancellationToken) -> Result<Outcome> {
    let sup = &app.supervisor;
    let config = streams::launch_config(&app.db, id).await?;
    let key = app.cipher.decrypt(&config.stream_key_enc)?;
    let (url, loop_video) = (config.rtmp_url, config.loop_video);

    let mut child = Command::new(env_or("FFMPEG", "ffmpeg"))
        .args(["-hide_banner", "-loglevel", "warning", "-nostats"])
        .args(["-progress", "pipe:1", "-stats_period", "2", "-re"])
        .args(["-stream_loop", if loop_video { "-1" } else { "0" }, "-i"])
        .arg(app.video_path(config.video_id))
        .args(["-map", "0:v:0", "-map", "0:a:0", "-c", "copy"])
        .args(["-f", "flv", "-flvflags", "no_duration_filesize"])
        .arg(format!("{url}/{key}"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .context("cannot run ffmpeg")?;
    sup.log(id, "Menghubungkan...");
    sup.update(id, |r| {
        if r.state != "stopping" {
            r.state = "connecting";
        }
    });

    let stderr = child.stderr.take().context("stderr")?;
    let log_app = app.clone();
    let last_line = Arc::new(Mutex::new(None::<String>));
    let last_line_writer = last_line.clone();
    let stderr_task = tokio::spawn(async move {
        let mut lines = BufReader::new(stderr).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            let line = redact(&line, &key);
            log_app.supervisor.log(id, &line);
            *last_line_writer.lock().unwrap_or_else(|e| e.into_inner()) = Some(line);
        }
    });

    let mut progress = BufReader::new(child.stdout.take().context("stdout")?).lines();
    let mut position = 0i64;
    let mut deadline = Instant::now() + STALL;
    loop {
        tokio::select! {
            _ = cancel.cancelled() => {
                quit(&mut child).await;
                return Ok(Outcome::Cancelled);
            }
            _ = tokio::time::sleep_until(deadline) => {
                let _ = child.kill().await;
                return Ok(Outcome::Failed("no data sent (stalled)".into()));
            }
            line = progress.next_line() => {
                let Ok(Some(line)) = line else { break };
                let Some(us) = line.strip_prefix("out_time_us=").and_then(|v| v.parse().ok())
                else { continue };
                if us > position {
                    if position == 0 {
                        sup.log(id, "Live");
                        sup.update(id, |r| if r.state != "stopping" { r.state = "live" });
                    }
                    position = us;
                    deadline = Instant::now() + STALL;
                }
            }
        }
    }

    // Progress ended, so FFmpeg is exiting.
    let status = match tokio::time::timeout(Duration::from_secs(10), child.wait()).await {
        Ok(status) => status?,
        Err(_) => {
            child.kill().await?;
            return Ok(Outcome::Failed("ffmpeg did not stop".into()));
        }
    };
    let _ = tokio::time::timeout(Duration::from_secs(2), stderr_task).await;
    if status.success() && !loop_video {
        return Ok(Outcome::Finished);
    }
    let detail = last_line.lock().unwrap_or_else(|e| e.into_inner()).take();
    Ok(Outcome::Failed(
        detail.unwrap_or_else(|| format!("ffmpeg exited ({status})")),
    ))
}

/// Asks FFmpeg to close the RTMP session properly, then insists.
async fn quit(child: &mut Child) {
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(b"q").await;
        let _ = stdin.flush().await;
        if tokio::time::timeout(Duration::from_secs(5), child.wait())
            .await
            .is_ok()
        {
            return;
        }
    }
    let _ = child.kill().await;
}

/// FFmpeg prints the full target URL in errors.
pub fn redact(line: &str, key: &str) -> String {
    if key.is_empty() {
        return line.to_owned();
    }
    line.replace(key, "***")
}
