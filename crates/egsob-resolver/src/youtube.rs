// SPDX-License-Identifier: GPL-3.0-only
//! The live stream URLs of a video channel, with yt-dlp and Deno (Chat Master D-168, D-198,
//! D-231).

use std::path::Path;
use std::time::Duration;

use crate::error::ResolverError;
use crate::process::run_with_timeout;

/// yt-dlp format: H.264 video up to 1080p with the best audio, as two streams or one, else the
/// best video with the best audio (D-231).
pub const LIVE_FORMAT: &str =
    "bv*[vcodec^=avc1][height<=1080]+ba/b[vcodec^=avc1][height<=1080]/bv*+ba/b";

/// The URLs of a live stream: the video, and the audio when it is a separate stream.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveStream {
    /// The video stream, with the audio when `audio` is `None`.
    pub video: String,
    /// The separate audio stream, if any.
    pub audio: Option<String>,
}

/// The page of a channel's live stream, e.g. `@euronewspt` → `https://www.youtube.com/@euronewspt/live`.
#[must_use]
pub fn live_page_url(handle: &str) -> String {
    format!("https://www.youtube.com/{handle}/live")
}

/// Resolves the live stream of channel `handle` to URLs that mpv can play, running
/// `yt_dlp` with `deno` as its JavaScript runtime, for at most `timeout`. yt-dlp prints the
/// video URL first and the separate audio URL, if any, on the next line.
///
/// # Errors
///
/// [`ResolverError::Tool`] when yt-dlp fails or prints no URL,
/// [`ResolverError::Timeout`] when it runs too long.
pub fn resolve_live(
    yt_dlp: &Path,
    deno: &Path,
    handle: &str,
    timeout: Duration,
) -> Result<LiveStream, ResolverError> {
    let runtime = format!("deno:{}", deno.display());
    let page = live_page_url(handle);
    let args = [
        "--ignore-config",
        "--js-runtimes",
        runtime.as_str(),
        "-f",
        LIVE_FORMAT,
        "-g",
        page.as_str(),
    ];
    let output = run_with_timeout(yt_dlp, &args, timeout)?;
    let mut urls = output
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty());
    let video = urls.next().ok_or_else(|| ResolverError::Tool {
        command: "yt-dlp".to_owned(),
        message: format!("no stream URL for {handle}"),
    })?;
    Ok(LiveStream {
        video: video.to_owned(),
        audio: urls.next().map(str::to_owned),
    })
}
