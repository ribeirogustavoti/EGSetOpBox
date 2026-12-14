// SPDX-License-Identifier: GPL-3.0-only
//! Background live resolve against a fake yt-dlp in a temporary state directory, and the DRM
//! check against a local HTTP server.

use std::fs;
use std::io::{self, Read, Write};
use std::net::TcpListener;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::thread;
use std::time::{Duration, Instant};

use egsob_core::{CoreError, DRM_REASON, LiveResolve, Stream};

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
fn resolves_a_video_by_id() {
    let stream = wait(&LiveResolve::start_video_in(&dirs().two, "abc")).unwrap();
    assert_eq!(stream.video, "https://v.example/v.m3u8");
    let error = wait(&LiveResolve::start_video_in(&dirs().empty, "abc")).unwrap_err();
    assert_eq!(error.to_string(), "yt-dlp: no stream URL for abc");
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

/// Serves `body` once on a local port; the URL of `path` on it.
fn serve_once(path: &str, body: &'static str) -> io::Result<String> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let url = format!("http://{}/{path}", listener.local_addr()?);
    thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let mut request = [0; 1024];
            let _request_length = stream.read(&mut request);
            let head = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            stream.write_all(head.as_bytes()).ok();
            stream.write_all(body.as_bytes()).ok();
        }
    });
    Ok(url)
}

#[test]
fn a_manifest_with_drm_is_not_played() {
    let widevine = r#"<MPD><ContentProtection schemeIdUri="urn:uuid:edef8ba9-79d6-4ace-a3c8-27dcd51d21ed"/></MPD>"#;
    let url = serve_once("drm.mpd", widevine).unwrap();
    assert!(LiveResolve::checks(&url));
    let error = wait(&LiveResolve::start_url(&url)).unwrap_err();
    assert_eq!(error.to_string(), DRM_REASON);
}

#[test]
fn a_clear_manifest_or_a_failed_check_plays_the_url() {
    let url = serve_once("clear.m3u8", "#EXTM3U\n#EXTINF:4,\ns1.ts\n").unwrap();
    assert_eq!(wait(&LiveResolve::start_url(&url)).unwrap().video, url);
    let closed = "http://127.0.0.1:9/live.m3u8";
    assert_eq!(wait(&LiveResolve::start_url(closed)).unwrap().video, closed);
    assert!(!LiveResolve::checks("/srv/media/video.mp4"));
}
