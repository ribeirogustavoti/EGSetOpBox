// SPDX-License-Identifier: GPL-3.0-only
//! Live and video resolve against a fake yt-dlp: one stream, separate video and audio, no
//! stream.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;

use egsob_resolver::{
    LIVE_FORMAT, LiveStream, make_executable, resolve_live, resolve_video, video_page_url,
};

const LIMIT: Duration = Duration::from_secs(5);

/// Writes a fake yt-dlp that checks the format argument and prints `lines`.
fn fake_yt_dlp(name: &str, lines: &str) -> io::Result<PathBuf> {
    let dir = std::env::temp_dir().join(format!("egsob-youtube-{name}-{}", std::process::id()));
    fs::create_dir_all(&dir)?;
    let script = dir.join("yt-dlp");
    let body = format!(
        "#!/bin/sh\n[ \"$5\" = '{LIVE_FORMAT}' ] || {{ echo 'ERROR: wrong format' >&2; exit 2; }}\n[ \"$7\" = https://www.youtube.com/@test/live ] || [ \"$7\" = 'https://www.youtube.com/watch?v=abc' ] || exit 3\nprintf '{lines}'\n"
    );
    fs::write(&script, body)?;
    make_executable(&script).map_err(io::Error::other)?;
    Ok(script)
}

/// The path that `result` holds; panics when it could not be written.
fn written(result: io::Result<PathBuf>) -> PathBuf {
    match result {
        Ok(path) => path,
        Err(error) => panic!("cannot write a fake yt-dlp: {error}"),
    }
}

/// The fake yt-dlps, all written before any test runs one: a script still open for writing in
/// another test's child process cannot be run ("Text file busy").
struct Fakes {
    one: PathBuf,
    two: PathBuf,
    none: PathBuf,
}

fn fakes() -> &'static Fakes {
    static FAKES: OnceLock<Fakes> = OnceLock::new();
    FAKES.get_or_init(|| Fakes {
        one: written(fake_yt_dlp("one", "https://example/av.m3u8\\n")),
        two: written(fake_yt_dlp(
            "two",
            "https://example/v.m3u8\\nhttps://example/a.m3u8\\n",
        )),
        none: written(fake_yt_dlp("none", "\\n")),
    })
}

fn resolve(script: &Path) -> Result<LiveStream, egsob_resolver::ResolverError> {
    resolve_live(script, Path::new("/bin/true"), "@test", LIMIT)
}

#[test]
fn one_line_is_a_stream_with_its_audio() {
    let stream = resolve(&fakes().one).unwrap();
    assert_eq!(stream.video, "https://example/av.m3u8");
    assert_eq!(stream.audio, None);
}

#[test]
fn two_lines_are_video_then_audio() {
    let stream = resolve(&fakes().two).unwrap();
    assert_eq!(stream.video, "https://example/v.m3u8");
    assert_eq!(stream.audio.as_deref(), Some("https://example/a.m3u8"));
}

#[test]
fn no_output_is_an_error() {
    let error = resolve(&fakes().none).unwrap_err();
    assert_eq!(error.to_string(), "yt-dlp: no stream URL for @test");
}

#[test]
fn a_video_is_resolved_from_its_page() {
    assert_eq!(video_page_url("abc"), "https://www.youtube.com/watch?v=abc");
    let stream = resolve_video(&fakes().two, Path::new("/bin/true"), "abc", LIMIT).unwrap();
    assert_eq!(stream.video, "https://example/v.m3u8");
    let error = resolve_video(&fakes().none, Path::new("/bin/true"), "abc", LIMIT).unwrap_err();
    assert_eq!(error.to_string(), "yt-dlp: no stream URL for abc");
}
