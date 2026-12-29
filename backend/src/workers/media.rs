//! Turns uploads into files that can be streamed with `-c copy`.
//! One at a time and at low priority, so live streams are not starved.

use std::{path::Path, process::Stdio, time::Duration};

use anyhow::{Context, Result, bail};
use serde_json::Value;
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, BufReader},
    process::Command,
};

use crate::{
    App, env_or,
    models::{Orientation, Profile, Quality},
    repositories::videos,
    services::import,
};

/// YouTube wants a keyframe at least every 4 seconds.
const MAX_KEYFRAME_GAP: f64 = 4.1;

/// The limits a profile stands for.
pub struct Limits {
    /// Longest and shortest side in pixels.
    pub long: i64,
    pub short: i64,
    /// Bit rate cap when encoding, in kbit/s.
    pub max_rate: i64,
    /// A source above this is encoded again instead of copied.
    pub copy_rate: i64,
    pub max_fps: u32,
}

pub fn limits(quality: Quality) -> Limits {
    let (long, short, max_rate, copy_rate, max_fps) = match quality {
        Quality::P1080 => (1920, 1080, 4500, 8000, 60),
        Quality::P720 => (1280, 720, 2500, 3500, 30),
        Quality::P480 => (854, 480, 1200, 1800, 30),
    };
    Limits {
        long,
        short,
        max_rate,
        copy_rate,
        max_fps,
    }
}

/// The exact frame a forced orientation produces.
fn frame(profile: Profile) -> Option<(i64, i64)> {
    let l = limits(profile.quality);
    match profile.orientation {
        Orientation::Original => None,
        Orientation::Landscape => Some((l.long, l.short)),
        Orientation::Portrait => Some((l.short, l.long)),
    }
}

/// FFmpeg filter: shrink to the limits, or fit into the forced frame with bars.
pub fn video_filter(profile: Profile) -> String {
    let Limits { long, short, .. } = limits(profile.quality);
    match frame(profile) {
        Some((w, h)) => format!(
            "scale={w}:{h}:force_original_aspect_ratio=decrease:force_divisible_by=2,\
             pad={w}:{h}:(ow-iw)/2:(oh-ih)/2,setsar=1,format=yuv420p"
        ),
        None => format!(
            "scale=w='if(gte(iw,ih),min({long},iw),min({short},iw))':\
             h='if(gte(iw,ih),min({short},ih),min({long},ih))':\
             force_original_aspect_ratio=decrease:force_divisible_by=2,format=yuv420p"
        ),
    }
}

/// Whether the picture can go out as it is, without encoding.
pub fn fits(profile: Profile, width: i64, height: i64, bit_rate: i64, fps: f64) -> bool {
    let l = limits(profile.quality);
    let size_ok = match frame(profile) {
        Some(wanted) => (width, height) == wanted,
        None => width.max(height) <= l.long && width.min(height) <= l.short,
    };
    size_ok && bit_rate <= l.copy_rate * 1000 && fps <= f64::from(l.max_fps) + 0.5
}

pub async fn run(app: App) {
    if let Err(e) = import::fail_interrupted(&app).await {
        tracing::error!("cannot clean up downloads: {e:#}");
    }
    add_missing_thumbnails(&app).await;
    // Work interrupted by a restart starts over.
    if let Err(e) = videos::requeue_processing(&app.db).await {
        tracing::error!("cannot requeue videos: {e}");
    }
    loop {
        let worked = tokio::select! {
            _ = app.shutdown.cancelled() => return,
            r = process_next(&app) => r,
        };
        match worked {
            Ok(true) => continue,
            Ok(false) => {}
            Err(e) => tracing::error!("media worker: {e:#}"),
        }
        tokio::select! {
            _ = app.shutdown.cancelled() => return,
            _ = app.media_wake.notified() => {}
            _ = tokio::time::sleep(Duration::from_secs(30)) => {}
        }
    }
}

async fn process_next(app: &App) -> Result<bool> {
    let id = videos::claim_next_queued(&app.db).await?;
    let Some(id) = id else { return Ok(false) };

    let input = app.upload_path(id);
    let output = app.video_path(id);
    let profile = videos::profile(&app.db, id).await?;
    let report = |ratio| {
        *app.converting.lock().unwrap_or_else(|e| e.into_inner()) = Some((id, ratio));
    };
    report(0.0);
    // The upload is only worth keeping if another try could succeed.
    let mut keep_input = false;
    match normalise(&input, &output, profile, report).await {
        Ok(info) => {
            let size = tokio::fs::metadata(&output).await?.len() as i64;
            // Before the status changes, so a ready video always has its picture.
            make_thumbnail(app, id, info.duration).await;
            videos::mark_ready(&app.db, id, size, info.duration, info.width, info.height).await?;
            tracing::info!("video {id} ready");
        }
        Err(e) => {
            tracing::warn!("video {id} failed: {e:#}");
            let _ = tokio::fs::remove_file(&output).await;
            // The details can hold server paths, so only the log gets them.
            let code = failure_code(&e);
            keep_input = code != "not_a_video";
            videos::mark_failed(&app.db, id, code).await?;
        }
    }
    *app.converting.lock().unwrap_or_else(|e| e.into_inner()) = None;
    if !keep_input {
        let _ = tokio::fs::remove_file(&input).await;
    }
    Ok(true)
}

/// A preview is a nicety: failing to make one never fails the video.
async fn make_thumbnail(app: &App, id: i64, duration: f64) {
    let mut cmd = low_priority(&env_or("FFMPEG", "ffmpeg"));
    // One second in skips the black frame many videos open with.
    let at = (duration / 2.0).min(1.0);
    cmd.args([
        "-nostdin",
        "-v",
        "error",
        "-y",
        "-ss",
        &format!("{at:.2}"),
        "-i",
    ])
    .arg(app.video_path(id))
    .args(["-frames:v", "1", "-vf", "scale=480:-2", "-q:v", "4"])
    .arg(app.thumbnail_path(id));
    match cmd.output().await {
        Ok(out) if out.status.success() => {}
        Ok(out) => tracing::warn!(
            "no thumbnail for video {id}: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ),
        Err(e) => tracing::warn!("no thumbnail for video {id}: {e}"),
    }
}

/// Covers videos prepared before thumbnails existed.
async fn add_missing_thumbnails(app: &App) {
    let Ok(all) = videos::list(&app.db).await else {
        return;
    };
    for v in all.iter().filter(|v| v.status == "ready") {
        if !app.thumbnail_path(v.id).exists() {
            make_thumbnail(app, v.id, v.duration.unwrap_or(0.0)).await;
        }
    }
}

/// Marks an error as being about the uploaded file.
#[derive(Debug)]
struct Unreadable;

impl std::fmt::Display for Unreadable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("not a readable video file")
    }
}

/// The short code the web app explains to the user.
pub fn failure_code(error: &anyhow::Error) -> &'static str {
    let tool_missing = error.chain().any(|cause| {
        cause
            .downcast_ref::<std::io::Error>()
            .is_some_and(|e| e.kind() == std::io::ErrorKind::NotFound)
            && error.to_string().starts_with("cannot run")
    });
    if tool_missing {
        "ffmpeg_missing"
    } else if error.downcast_ref::<Unreadable>().is_some() {
        "not_a_video"
    } else {
        "conversion_failed"
    }
}

struct Info {
    duration: f64,
    width: i64,
    height: i64,
    copy_video: bool,
    copy_audio: bool,
    has_audio: bool,
}

async fn normalise(
    input: &Path,
    output: &Path,
    profile: Profile,
    report: impl Fn(f32),
) -> Result<Info> {
    // A missing ffprobe must not be reported as a bad file.
    let src = match probe(input, profile).await {
        Ok(info) => info,
        Err(e) if e.to_string().starts_with("cannot run") => return Err(e),
        Err(e) => return Err(e.context(Unreadable)),
    };
    let copy_video = src.copy_video && keyframes_ok(input).await.unwrap_or(false);

    let mut cmd = low_priority(&env_or("FFMPEG", "ffmpeg"));
    cmd.args(["-nostdin", "-v", "error", "-nostats", "-progress", "pipe:1"])
        .args(["-y", "-i"])
        .arg(input);
    if !src.has_audio {
        // Platforms expect an audio track, so add silence.
        cmd.args([
            "-f",
            "lavfi",
            "-i",
            "anullsrc=r=44100:cl=stereo",
            "-shortest",
        ]);
    }
    cmd.args([
        "-map",
        "0:v:0",
        "-map",
        if src.has_audio { "0:a:0" } else { "1:a:0" },
    ]);
    if copy_video {
        cmd.args(["-c:v", "copy"]);
    } else {
        cmd.args([
            "-c:v",
            "libx264",
            "-preset",
            "veryfast",
            "-crf",
            "21",
            "-fps_mode",
            "cfr",
            "-force_key_frames",
            "expr:gte(t,n_forced*2)",
        ]);
        let l = limits(profile.quality);
        cmd.args(["-vf", &video_filter(profile)])
            .args(["-maxrate", &format!("{}k", l.max_rate)])
            .args(["-bufsize", &format!("{}k", l.max_rate * 2)])
            .args(["-fpsmax", &l.max_fps.to_string()]);
    }
    if src.copy_audio {
        cmd.args(["-c:a", "copy"]);
    } else {
        cmd.args(["-c:a", "aac", "-b:a", "128k", "-ar", "44100", "-ac", "2"]);
    }
    cmd.args(["-movflags", "+faststart", "-f", "mp4"])
        .arg(output);

    let mut child = cmd
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("cannot run ffmpeg")?;
    let mut errors = child.stderr.take().context("stderr")?;
    let mut progress = BufReader::new(child.stdout.take().context("stdout")?).lines();
    // Both pipes are drained together, or a full one would stall FFmpeg.
    let watch = async {
        while let Ok(Some(line)) = progress.next_line().await {
            let done = line.strip_prefix("out_time_us=");
            if let Some(us) = done.and_then(|v| v.parse::<i64>().ok()) {
                let ratio = us as f64 / 1e6 / src.duration.max(0.001);
                report(ratio.clamp(0.0, 1.0) as f32);
            }
        }
    };
    let mut stderr = Vec::new();
    let (_, read) = tokio::join!(watch, errors.read_to_end(&mut stderr));
    read?;
    if !child.wait().await?.success() {
        let stderr = String::from_utf8_lossy(&stderr);
        let last = stderr.lines().last().unwrap_or("no message");
        bail!("Conversion failed: {last}");
    }
    probe(output, profile).await
}

async fn ffprobe(args: &[&str], file: &Path) -> Result<Value> {
    let out = Command::new(env_or("FFPROBE", "ffprobe"))
        .args(["-v", "error", "-of", "json"])
        .args(args)
        .arg(file)
        .stdin(Stdio::null())
        .kill_on_drop(true)
        .output()
        .await
        .context("cannot run ffprobe")?;
    if !out.status.success() {
        bail!("{}", String::from_utf8_lossy(&out.stderr).trim());
    }
    Ok(serde_json::from_slice(&out.stdout)?)
}

async fn probe(file: &Path, profile: Profile) -> Result<Info> {
    let json = ffprobe(&["-show_format", "-show_streams"], file).await?;
    let empty = Vec::new();
    let tracks = json["streams"].as_array().unwrap_or(&empty);
    let find = |kind: &str| tracks.iter().find(|s| s["codec_type"] == kind);
    let video = find("video").context("no video track")?;
    let audio = find("audio");
    let duration = json["format"]["duration"]
        .as_str()
        .and_then(|d| d.parse().ok())
        .context("unknown duration")?;
    let (width, height) = (
        video["width"].as_i64().unwrap_or(0),
        video["height"].as_i64().unwrap_or(0),
    );
    let bitrate: i64 = video["bit_rate"]
        .as_str()
        .and_then(|b| b.parse().ok())
        .unwrap_or(i64::MAX);
    // Rotation is metadata, which FLV cannot carry.
    let rotated = video["side_data_list"]
        .as_array()
        .is_some_and(|l| l.iter().any(|d| d["rotation"].as_i64().unwrap_or(0) != 0));
    let fps = video["avg_frame_rate"]
        .as_str()
        .and_then(|r| r.split_once('/'))
        .and_then(|(n, d)| Some(n.parse::<f64>().ok()? / d.parse::<f64>().ok()?))
        .filter(|f| f.is_finite())
        .unwrap_or(0.0);
    Ok(Info {
        duration,
        width,
        height,
        copy_video: video["codec_name"] == "h264"
            && video["pix_fmt"] == "yuv420p"
            && fits(profile, width, height, bitrate, fps)
            && !rotated,
        copy_audio: audio.is_some_and(|a| {
            a["codec_name"] == "aac"
                && a["channels"].as_i64().unwrap_or(0) <= 2
                && matches!(a["sample_rate"].as_str(), Some("44100" | "48000"))
        }),
        has_audio: audio.is_some(),
    })
}

/// Checks keyframe spacing over the whole video.
async fn keyframes_ok(file: &Path) -> Result<bool> {
    // CSV, not JSON: hours of video hold hundreds of thousands of packets.
    let out = Command::new(env_or("FFPROBE", "ffprobe"))
        .args(["-v", "error", "-select_streams", "v:0"])
        .args(["-show_entries", "packet=pts_time,flags", "-of", "csv=p=0"])
        .arg(file)
        .stdin(Stdio::null())
        .kill_on_drop(true)
        .output()
        .await
        .context("cannot run ffprobe")?;
    if !out.status.success() {
        bail!("{}", String::from_utf8_lossy(&out.stderr).trim());
    }
    Ok(gaps_ok(&keyframe_marks(&String::from_utf8_lossy(
        &out.stdout,
    ))))
}

/// Keyframe times from `pts_time,flags` lines, followed by the end of the video.
pub fn keyframe_marks(csv: &str) -> Vec<f64> {
    let mut marks = Vec::new();
    let mut end: Option<f64> = None;
    for line in csv.lines() {
        let mut fields = line.split(',');
        let Some(time) = fields.next().and_then(|t| t.parse::<f64>().ok()) else {
            continue;
        };
        end = Some(end.map_or(time, |e| e.max(time)));
        if fields.next().is_some_and(|flags| flags.contains('K')) {
            marks.push(time);
        }
    }
    // The tail after the last keyframe counts as a gap as well.
    marks.extend(end);
    marks
}

pub fn gaps_ok(marks: &[f64]) -> bool {
    marks.len() >= 2 && marks.windows(2).all(|w| w[1] - w[0] <= MAX_KEYFRAME_GAP)
}

fn low_priority(program: &str) -> Command {
    let mut cmd = if cfg!(unix) {
        let mut c = Command::new("nice");
        c.args(["-n", "19", program]);
        c
    } else {
        Command::new(program)
    };
    cmd.stdin(Stdio::null()).kill_on_drop(true);
    cmd
}
