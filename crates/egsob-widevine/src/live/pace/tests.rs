// SPDX-License-Identifier: GPL-3.0-only
//! When a slow piece of a live stream is named, and how, and the summaries, with fake time.

use std::time::{Duration, Instant};

use super::{Pace, QUIET, SUMMARY};

const LENGTH: Duration = Duration::from_millis(1920);
const DOWNLOAD: Duration = Duration::from_millis(400);
const SLOW: Duration = Duration::from_secs(17);

#[test]
fn a_piece_in_time_gives_nothing() {
    let mut pace = Pace::default();
    let now = Instant::now();
    let rest = LENGTH.saturating_sub(DOWNLOAD);
    assert_eq!(pace.warning(now, LENGTH, DOWNLOAD, Duration::ZERO), None);
    assert_eq!(pace.warning(now, LENGTH, DOWNLOAD, rest), None);
    // Nor does it keep the next slow one quiet.
    assert!(pace.warning(now, LENGTH, DOWNLOAD, SLOW).is_some());
}

#[test]
fn a_slow_piece_is_named_with_its_times() {
    let warning = Pace::default().warning(Instant::now(), LENGTH, DOWNLOAD, SLOW);
    assert_eq!(
        warning.as_deref(),
        Some("17.4 s to get 1.9 s: download 0.4 s, decryption 17.0 s")
    );
}

#[test]
fn slow_pieces_are_named_at_most_once_a_minute() {
    let mut pace = Pace::default();
    let start = Instant::now();
    let mut slow_after = |time| {
        let warning = pace.warning(start + time, LENGTH, SLOW, DOWNLOAD);
        warning.is_some()
    };
    assert!(slow_after(Duration::ZERO));
    assert!(!slow_after(Duration::from_millis(59_999)));
    assert!(slow_after(QUIET));
    assert!(!slow_after(QUIET + Duration::from_secs(1)));
    assert_eq!(QUIET, Duration::from_mins(1));
}

#[test]
fn pieces_are_summed_up_every_ten_seconds() {
    let mut pace = Pace::default();
    let start = Instant::now();
    let decryption = Duration::from_millis(20);
    assert_eq!(pace.summary(start, DOWNLOAD, decryption), None);
    assert_eq!(
        pace.summary(start + LENGTH, Duration::from_millis(200), decryption),
        None
    );
    assert_eq!(
        pace.summary(start + SUMMARY, Duration::from_millis(330), decryption)
            .as_deref(),
        Some("3 pieces, download avg 0.31 s, decryption avg 0.02 s")
    );
    // The count starts again.
    assert_eq!(
        pace.summary(start + SUMMARY + LENGTH, DOWNLOAD, decryption),
        None
    );
}
