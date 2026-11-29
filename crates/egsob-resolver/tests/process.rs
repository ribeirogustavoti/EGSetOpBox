// SPDX-License-Identifier: GPL-3.0-only
//! Running tools with a time limit (with /bin/sh), and the live page URL.

use std::path::Path;
use std::time::{Duration, Instant};

use egsob_resolver::{ResolverError, live_page_url, run_with_timeout};

const SH: &str = "/bin/sh";
const LIMIT: Duration = Duration::from_secs(5);

#[test]
fn returns_standard_output_on_success() {
    let out = run_with_timeout(
        Path::new(SH),
        &["-c", "echo https://example/live.m3u8"],
        LIMIT,
    );
    assert_eq!(out.unwrap(), "https://example/live.m3u8\n");
}

#[test]
fn reports_the_last_error_line_on_failure() {
    let script = "echo first >&2; echo 'ERROR: stream offline' >&2; exit 1";
    let error = run_with_timeout(Path::new(SH), &["-c", script], LIMIT).unwrap_err();
    assert_eq!(error.to_string(), "sh: ERROR: stream offline");
}

#[test]
fn kills_a_tool_that_runs_too_long() {
    let start = Instant::now();
    let error = run_with_timeout(
        Path::new(SH),
        &["-c", "sleep 30"],
        Duration::from_millis(300),
    );
    assert!(
        matches!(error, Err(ResolverError::Timeout { .. })),
        "{error:?}"
    );
    assert!(start.elapsed() < Duration::from_secs(5));
}

#[test]
fn reports_a_missing_program() {
    let error = run_with_timeout(Path::new("/nonexistent/yt-dlp"), &[], LIMIT);
    assert!(
        matches!(error, Err(ResolverError::Tool { .. })),
        "{error:?}"
    );
}

#[test]
fn live_page_of_a_handle() {
    assert_eq!(
        live_page_url("@euronewspt"),
        "https://www.youtube.com/@euronewspt/live"
    );
}
