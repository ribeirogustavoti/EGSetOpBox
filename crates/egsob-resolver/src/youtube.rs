// SPDX-License-Identifier: GPL-3.0-only
//! The live stream URL of a video channel, with yt-dlp and Deno (Chat Master D-168, D-198).

use std::path::Path;
use std::time::Duration;

use crate::error::ResolverError;
use crate::process::run_with_timeout;

/// yt-dlp format: H.264 up to 1080p in one stream, else the best single stream (D-168).
pub const LIVE_FORMAT: &str = "b[vcodec^=avc1][height<=1080]/b";

/// The page of a channel's live stream, e.g. `@euronewspt` → `https://www.youtube.com/@euronewspt/live`.
#[must_use]
pub fn live_page_url(handle: &str) -> String {
    format!("https://www.youtube.com/{handle}/live")
}

/// Resolves the live stream of channel `handle` to a URL that mpv can play, running
/// `yt_dlp` with `deno` as its JavaScript runtime, for at most `timeout`.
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
) -> Result<String, ResolverError> {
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
    output
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(str::to_owned)
        .ok_or_else(|| ResolverError::Tool {
            command: "yt-dlp".to_owned(),
            message: format!("no stream URL for {handle}"),
        })
}
