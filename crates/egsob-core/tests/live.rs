// SPDX-License-Identifier: GPL-3.0-only
//! Background live resolve against a fake yt-dlp in a temporary state directory.

use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::thread;
use std::time::{Duration, Instant};

use egsob_core::{CoreError, LiveResolve, Stream};

/// A state directory whose `yt-dlp/yt-dlp` prints `lines`, or none when `lines` is `None`.
fn state_dir(name: &str, lines: Option<&str>) -> io::Result<PathBuf> {
    let dir = std::env::temp_dir().join(format!("egsob-live-{name}-{}", std::process::id()));
    fs::create_dir_all(dir.join("yt-dlp"))?;
    if let Some(lines) = lines {
        let script = dir.join("yt-dlp/yt-dlp");
        fs::write(&script, format!("#!/bin/sh\nprintf '{lines}'\n"))?;
        fs::set_permissions(&script, fs::Permissions::from_mode(0o755))?;
    }
    Ok(dir)
}

/// The path that `result` holds; panics when it could not be written.
fn written(result: io::Result<PathBuf>) -> PathBuf {
    match result {
        Ok(path) => path,
        Err(error) => panic!("cannot write a state directory: {error}"),
    }
}

/// The state directories, all written before any test runs a fake yt-dlp: a script still open
/// for writing in another test's child process cannot be run ("Text file busy").
struct Dirs {
    two: PathBuf,
    missing: PathBuf,
    empty: PathBuf,
}

fn dirs() -> &'static Dirs {
    static DIRS: OnceLock<Dirs> = OnceLock::new();
    DIRS.get_or_init(|| Dirs {
        two: written(state_dir(
            "two",
            Some("https://v.example/v.m3u8\\nhttps://a.example/a.m3u8\\n"),
        )),
        missing: written(state_dir("missing", None)),
        empty: written(state_dir("empty", Some("\\n"))),
    })
}

/// Polls `resolve` every 20 ms until it has a result, for at most 10 s.
fn wait(resolve: &LiveResolve) -> Result<Stream, CoreError> {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        if let Some(result) = resolve.poll() {
            return result;
        }
        assert!(Instant::now() < deadline, "timed out after 10 s");
        thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn resolves_video_and_audio_in_the_background() {
    let stream = wait(&LiveResolve::start_in(&dirs().two, "@test")).unwrap();
    assert_eq!(stream.video, "https://v.example/v.m3u8");
    assert_eq!(stream.audio.as_deref(), Some("https://a.example/a.m3u8"));
}

#[test]
fn reports_a_missing_yt_dlp() {
    let error = wait(&LiveResolve::start_in(&dirs().missing, "@test")).unwrap_err();
    assert_eq!(error.to_string(), "yt-dlp is not installed yet");
}

#[test]
fn reports_a_failed_resolve() {
    let error = wait(&LiveResolve::start_in(&dirs().empty, "@test")).unwrap_err();
    assert_eq!(error.to_string(), "yt-dlp: no stream URL for @test");
}
