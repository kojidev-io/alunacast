use alunacast::models::{Orientation, Profile, Quality};
use alunacast::workers::{
    media::{failure_code, fits, gaps_ok, keyframe_marks, video_filter},
    metrics::{History, Sample},
    supervisor::{redact, retry_delay},
};

#[test]
fn retry_delay_grows_and_is_capped() {
    let secs: Vec<u64> = (0..8).map(|n| retry_delay(n).as_secs()).collect();
    assert_eq!(secs, [2, 4, 8, 16, 32, 60, 60, 60]);
}

#[test]
fn stream_key_never_reaches_logs() {
    let line = redact(
        "Error opening output rtmp://a/live2/abcd-1234: I/O error",
        "abcd-1234",
    );
    assert_eq!(line, "Error opening output rtmp://a/live2/***: I/O error");
}

#[test]
fn keyframes_must_be_close_enough() {
    assert!(gaps_ok(&[0.0, 2.0, 4.0, 5.0]));
    assert!(!gaps_ok(&[0.0, 30.0]));
    assert!(!gaps_ok(&[0.0]));
}

#[test]
fn a_late_keyframe_gap_is_found() {
    let early = "0.000000,K__\n2.000000,K__\n4.000000,K__\n";
    assert!(gaps_ok(&keyframe_marks(early)));
    let late = format!("{early}N/A,___\n600.000000,___\n");
    assert_eq!(keyframe_marks(&late), [0.0, 2.0, 4.0, 600.0]);
    assert!(!gaps_ok(&keyframe_marks(&late)));
}

#[test]
fn load_history_keeps_the_last_30_minutes() {
    let history = History::default();
    for at in 0..200 {
        history.push(Sample {
            at,
            cpu: 0.0,
            memory: 0.0,
        });
    }
    let samples = history.snapshot();
    assert_eq!(samples.len(), 180);
    assert_eq!((samples[0].at, samples[179].at), (20, 199));
}

fn profile(quality: Quality, orientation: Orientation) -> Profile {
    Profile {
        quality,
        orientation,
    }
}

#[test]
fn a_source_is_only_copied_when_it_already_fits() {
    let auto = profile(Quality::P1080, Orientation::Original);
    assert!(fits(auto, 1920, 1080, 6_000_000, 60.0));
    assert!(fits(auto, 1080, 1920, 6_000_000, 30.0));
    assert!(!fits(auto, 3840, 2160, 6_000_000, 30.0));

    let small = profile(Quality::P720, Orientation::Original);
    assert!(!fits(small, 1920, 1080, 2_000_000, 30.0));
    assert!(!fits(small, 1280, 720, 2_000_000, 60.0));
    assert!(!fits(small, 1280, 720, 5_000_000, 30.0));

    let tall = profile(Quality::P720, Orientation::Portrait);
    assert!(!fits(tall, 1280, 720, 2_000_000, 30.0));
    assert!(fits(tall, 720, 1280, 2_000_000, 30.0));
}

#[test]
fn a_forced_orientation_pads_into_an_exact_frame() {
    let tall = video_filter(profile(Quality::P720, Orientation::Portrait));
    assert!(tall.starts_with("scale=720:1280:"), "{tall}");
    assert!(tall.contains("pad=720:1280:"), "{tall}");
    let keep = video_filter(profile(Quality::P480, Orientation::Original));
    assert!(
        keep.contains("min(854,iw)") && !keep.contains("pad="),
        "{keep}"
    );
}

#[test]
fn a_failed_video_stores_a_short_code_without_paths() {
    let missing = anyhow::Error::from(std::io::Error::from(std::io::ErrorKind::NotFound))
        .context("cannot run ffmpeg");
    assert_eq!(failure_code(&missing), "ffmpeg_missing");
    let other = anyhow::anyhow!("C:\\data\\uploads\\2: End of file");
    assert_eq!(failure_code(&other), "conversion_failed");
}
