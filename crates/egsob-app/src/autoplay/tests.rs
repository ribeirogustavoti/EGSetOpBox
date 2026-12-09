// SPDX-License-Identifier: GPL-3.0-only
//! Auto-play order, timing and screens, with fake time.

use std::time::{Duration, Instant};

use egsob_core::{TestItem, TestSource};

use super::{AutoPlay, ERROR_TIME, LIVE_TIME, Report, SPLASH_TIME, Screen};

fn items() -> Vec<TestItem> {
    ["a", "b", "c"]
        .iter()
        .map(|name| TestItem {
            title: format!("Title {name}"),
            source: TestSource::Url(format!("/srv/{name}.mp4")),
        })
        .collect()
}

fn url(path: &str) -> TestSource {
    TestSource::Url(path.to_owned())
}

#[test]
fn an_empty_list_has_no_auto_play() {
    assert!(AutoPlay::new(Vec::new(), Instant::now()).is_none());
}

#[test]
fn loads_the_first_item_once() {
    let mut autoplay = AutoPlay::new(items(), Instant::now()).unwrap();
    assert_eq!(autoplay.take_load(), Some(url("/srv/a.mp4")));
    assert_eq!(autoplay.take_load(), None);
}

#[test]
fn splash_stays_at_least_three_seconds_and_until_started() {
    let start = Instant::now();
    let mut autoplay = AutoPlay::new(items(), start).unwrap();
    assert_eq!(
        autoplay.screen(start + Duration::from_secs(5)),
        Screen::Splash
    );
    autoplay.report(Report::Started, start + Duration::from_secs(1));
    assert_eq!(
        autoplay.screen(start + Duration::from_secs(2)),
        Screen::Splash
    );
    assert_eq!(autoplay.screen(start + SPLASH_TIME), Screen::Video);
}

#[test]
fn an_ended_item_is_followed_by_the_next_and_the_last_by_the_first() {
    let start = Instant::now();
    let mut autoplay = AutoPlay::new(items(), start).unwrap();
    autoplay.take_load();
    for expected in ["/srv/b.mp4", "/srv/c.mp4", "/srv/a.mp4"] {
        autoplay.report(Report::Started, start);
        autoplay.report(Report::Ended, start);
        assert_eq!(autoplay.take_load(), Some(url(expected)));
        assert_eq!(autoplay.screen(start + SPLASH_TIME), Screen::Splash);
    }
}

#[test]
fn an_error_shows_for_ten_seconds_then_the_next_item_loads() {
    let start = Instant::now();
    let mut autoplay = AutoPlay::new(items(), start).unwrap();
    autoplay.take_load();
    autoplay.report(Report::Failed("loading failed".to_owned()), start);
    let error = Screen::Error {
        title: "Title a".to_owned(),
        reason: "loading failed".to_owned(),
    };
    autoplay.tick(start + Duration::from_millis(9_999), false);
    assert_eq!(autoplay.screen(start + ERROR_TIME), error);
    assert_eq!(autoplay.take_load(), None);
    autoplay.tick(start + ERROR_TIME, false);
    assert_eq!(autoplay.take_load(), Some(url("/srv/b.mp4")));
    assert_eq!(autoplay.screen(start + ERROR_TIME), Screen::Splash);
}

#[test]
fn next_and_previous_move_on_any_screen_and_wrap() {
    let start = Instant::now();
    let mut autoplay = AutoPlay::new(items(), start).unwrap();
    autoplay.take_load();
    autoplay.previous();
    assert_eq!(autoplay.take_load(), Some(url("/srv/c.mp4")));
    assert_eq!(autoplay.title(), "Title c");
    autoplay.report(Report::Failed("loading failed".to_owned()), start);
    autoplay.next();
    assert_eq!(autoplay.take_load(), Some(url("/srv/a.mp4")));
    assert_eq!(autoplay.screen(start + SPLASH_TIME), Screen::Splash);
}

#[test]
fn repeated_failures_keep_the_first_error_time() {
    let start = Instant::now();
    let mut autoplay = AutoPlay::new(items(), start).unwrap();
    autoplay.take_load();
    autoplay.report(Report::Failed("first".to_owned()), start);
    autoplay.report(
        Report::Failed("again".to_owned()),
        start + Duration::from_secs(5),
    );
    assert_eq!(
        autoplay.screen(start + Duration::from_secs(5)),
        Screen::Error {
            title: "Title a".to_owned(),
            reason: "first".to_owned(),
        }
    );
    autoplay.tick(start + ERROR_TIME, false);
    assert_eq!(autoplay.take_load(), Some(url("/srv/b.mp4")));
}

#[test]
fn the_first_failure_asks_once_to_stop_the_player() {
    let start = Instant::now();
    let mut autoplay = AutoPlay::new(items(), start).unwrap();
    autoplay.take_load();
    assert!(!autoplay.take_stop());
    autoplay.report(Report::Failed("first".to_owned()), start);
    autoplay.report(Report::Failed("again".to_owned()), start);
    assert!(autoplay.take_stop());
    assert!(!autoplay.take_stop());
}

#[test]
fn moving_on_cancels_a_pending_stop() {
    let start = Instant::now();
    let mut autoplay = AutoPlay::new(items(), start).unwrap();
    autoplay.take_load();
    autoplay.report(Report::Failed("first".to_owned()), start);
    autoplay.next();
    assert!(!autoplay.take_stop());
    assert_eq!(autoplay.take_load(), Some(url("/srv/b.mp4")));
}

#[test]
fn a_live_item_moves_on_after_five_minutes() {
    let start = Instant::now();
    let mut autoplay = AutoPlay::new(items(), start).unwrap();
    autoplay.take_load();
    autoplay.report(Report::Started, start);
    autoplay.tick(start + Duration::from_secs(299), true);
    assert_eq!(autoplay.take_load(), None);
    autoplay.tick(start + LIVE_TIME, true);
    assert_eq!(autoplay.take_load(), Some(url("/srv/b.mp4")));
}

#[test]
fn an_item_with_a_duration_has_no_time_limit() {
    let start = Instant::now();
    let mut autoplay = AutoPlay::new(items(), start).unwrap();
    autoplay.take_load();
    autoplay.report(Report::Started, start);
    autoplay.tick(start + LIVE_TIME * 2, false);
    assert_eq!(autoplay.take_load(), None);
    assert_eq!(autoplay.screen(start + LIVE_TIME * 2), Screen::Video);
}

#[test]
fn the_live_time_counts_from_the_start_of_the_item() {
    let start = Instant::now();
    let mut autoplay = AutoPlay::new(items(), start).unwrap();
    autoplay.take_load();
    let started = start + Duration::from_secs(20);
    autoplay.report(Report::Started, started);
    autoplay.tick(start + LIVE_TIME, true);
    assert_eq!(autoplay.take_load(), None);
    autoplay.tick(started + LIVE_TIME, true);
    assert_eq!(autoplay.take_load(), Some(url("/srv/b.mp4")));
}
