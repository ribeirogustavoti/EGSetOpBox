// SPDX-License-Identifier: GPL-3.0-only
//! The names of Home's sections and when a screen's line is written.

use super::{Entry, log, section};

#[test]
fn home_sections_have_names() {
    assert_eq!(section(Entry::Movies), "movies");
    assert_eq!(section(Entry::Series), "series");
    assert_eq!(section(Entry::Search), "search");
    assert_eq!(section(Entry::Home), "home");
}

#[test]
fn a_name_is_kept_only_when_it_changes() {
    let mut last = None;
    log(&mut last, "home");
    assert_eq!(last, Some("home"));
    log(&mut last, "home");
    log(&mut last, "video");
    assert_eq!(last, Some("video"));
}
