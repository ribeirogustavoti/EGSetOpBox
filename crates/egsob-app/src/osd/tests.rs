// SPDX-License-Identifier: GPL-3.0-only
//! OSD timing, live detection, progress and time text.

use std::time::{Duration, Instant};

use super::{OSD_TIME, Osd, buffering_text, clock, content};

#[test]
fn shows_for_three_seconds_after_the_last_key_and_hides_at_once() {
    let start = Instant::now();
    let mut osd = Osd::default();
    assert!(!osd.is_visible(start));
    osd.show(start);
    osd.show(start + Duration::from_secs(2));
    assert!(osd.is_visible(start + Duration::from_millis(4_999)));
    assert!(!osd.is_visible(start + Duration::from_secs(2) + OSD_TIME));
    osd.show(start);
    osd.hide();
    assert!(!osd.is_visible(start));
}

#[test]
fn the_button_keeps_the_focus_only_while_the_osd_shows() {
    let start = Instant::now();
    let mut osd = Osd::default();
    osd.show(start);
    assert!(!osd.button_focused(start));
    osd.focus_button(true);
    assert!(osd.button_focused(start));
    assert!(!osd.button_focused(start + OSD_TIME));
    osd.focus_button(false);
    assert!(!osd.button_focused(start));
    osd.focus_button(true);
    osd.hide();
    osd.show(start);
    assert!(!osd.button_focused(start));
}

#[test]
fn no_duration_is_live() {
    let live = content(Some(12.0), None);
    assert!(live.live);
    assert_eq!(live.time_text, "");
}

#[test]
fn progress_and_time_text_of_a_file() {
    let half = content(Some(45.5), Some(91.0));
    assert!(!half.live);
    assert!((half.progress - 0.5).abs() < 0.001, "{}", half.progress);
    assert_eq!(half.time_text, "0:45 / 1:31");
    let start = content(None, Some(3_725.0));
    assert!(start.progress.abs() < f32::EPSILON);
    assert_eq!(start.time_text, "0:00 / 1:02:05");
    let past_end = content(Some(100.0), Some(90.0));
    assert!((past_end.progress - 1.0).abs() < f32::EPSILON);
}

#[test]
fn clock_uses_hours_only_from_one_hour() {
    assert_eq!(clock(Duration::from_secs(59)), "0:59");
    assert_eq!(clock(Duration::from_secs(754)), "12:34");
    assert_eq!(clock(Duration::from_secs(5_025)), "1:23:45");
}

#[test]
fn buffering_shows_the_percent_and_nothing_while_playing() {
    assert_eq!(buffering_text(Some(42)), "Buffering… 42 %");
    assert_eq!(buffering_text(Some(0)), "Buffering… 0 %");
    assert_eq!(buffering_text(None), "");
}
