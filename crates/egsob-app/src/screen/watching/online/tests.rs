// SPDX-License-Identifier: GPL-3.0-only
//! The daily limit's time and the note.

use super::{Online, until_text};

#[test]
fn the_limit_shows_its_utc_time() {
    assert_eq!(until_text("2026-12-24T13:03:15.000Z"), "until 13:03 UTC");
    assert_eq!(until_text("in 7 hours"), "");
    assert_eq!(until_text(""), "");
}

#[test]
fn nothing_going_on_has_no_note() {
    let online = Online::default();
    assert_eq!(online.note(), "");
    assert_eq!(online.found(), &[]);
    let limited = Online {
        limit: Some("until 13:03 UTC".to_owned()),
        ..Online::default()
    };
    assert_eq!(
        limited.note(),
        "Daily OpenSubtitles limit reached until 13:03 UTC"
    );
}
