// SPDX-License-Identifier: GPL-3.0-only
//! Auto-play order, timing and screens, with fake time.

use std::time::{Duration, Instant};

use egsob_core::TestItem;

use super::{AutoPlay, ERROR_TIME, Report, SPLASH_TIME, Screen};

fn items() -> Vec<TestItem> {
    ["a", "b", "c"]
        .iter()
        .map(|name| TestItem {
            title: format!("Title {name}"),
            url: format!("/srv/{name}.mp4"),
        })
        .collect()
}

#[test]
fn an_empty_list_has_no_auto_play() {
    assert!(AutoPlay::new(Vec::new(), Instant::now()).is_none());
}

#[test]
fn loads_the_first_item_once() {
    let mut autoplay = AutoPlay::new(items(), Instant::now()).unwrap();
    assert_eq!(autoplay.take_load().as_deref(), Some("/srv/a.mp4"));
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
        assert_eq!(autoplay.take_load().as_deref(), Some(expected));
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
    autoplay.tick(start + Duration::from_millis(9_999));
    assert_eq!(autoplay.screen(start + ERROR_TIME), error);
    assert_eq!(autoplay.take_load(), None);
    autoplay.tick(start + ERROR_TIME);
    assert_eq!(autoplay.take_load().as_deref(), Some("/srv/b.mp4"));
    assert_eq!(autoplay.screen(start + ERROR_TIME), Screen::Splash);
}

#[test]
fn next_and_previous_move_on_any_screen_and_wrap() {
    let start = Instant::now();
    let mut autoplay = AutoPlay::new(items(), start).unwrap();
    autoplay.take_load();
    autoplay.previous();
    assert_eq!(autoplay.take_load().as_deref(), Some("/srv/c.mp4"));
    assert_eq!(autoplay.title(), "Title c");
    autoplay.report(Report::Failed("loading failed".to_owned()), start);
    autoplay.next();
    assert_eq!(autoplay.take_load().as_deref(), Some("/srv/a.mp4"));
    assert_eq!(autoplay.screen(start + SPLASH_TIME), Screen::Splash);
}
