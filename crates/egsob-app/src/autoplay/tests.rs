// SPDX-License-Identifier: GPL-3.0-only
//! Auto-play order, timing and screens, with fake time.

use std::time::{Duration, Instant};

use egsob_core::{TestItem, TestSource};

use super::{AutoPlay, ERROR_TIME, Report, SPLASH_TIME, Screen};

mod protected;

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

/// Auto-play with OK pressed on the first item.
fn playing(now: Instant) -> AutoPlay {
    let mut autoplay = AutoPlay::new(items(), now);
    autoplay.play(0);
    autoplay
}

#[test]
fn an_empty_list_shows_and_plays_nothing() {
    let start = Instant::now();
    let mut autoplay = AutoPlay::new(Vec::new(), start);
    autoplay.play(0);
    autoplay.next();
    autoplay.previous();
    assert_eq!(autoplay.take_load(), None);
    assert_eq!((autoplay.index(), autoplay.title()), (0, ""));
    assert_eq!(autoplay.screen(start + SPLASH_TIME), Screen::List);
    autoplay.replace_after(0, items());
    autoplay.play(1);
    assert_eq!(autoplay.title(), "Title b");
}

#[test]
fn starts_on_the_splash_for_three_seconds_then_the_list() {
    let start = Instant::now();
    let mut autoplay = AutoPlay::new(items(), start);
    assert_eq!(autoplay.take_load(), None);
    assert_eq!(
        autoplay.screen(start + Duration::from_secs(2)),
        Screen::Splash
    );
    assert_eq!(autoplay.screen(start + SPLASH_TIME), Screen::List);
}

#[test]
fn ok_loads_the_picked_item_once_with_the_splash_until_started() {
    let start = Instant::now();
    let mut autoplay = AutoPlay::new(items(), start);
    autoplay.play(1);
    assert_eq!(autoplay.take_load(), Some(url("/srv/b.mp4")));
    assert_eq!(autoplay.take_load(), None);
    assert_eq!(autoplay.screen(start + SPLASH_TIME), Screen::Splash);
    autoplay.report(Report::Started, start + SPLASH_TIME);
    assert_eq!(autoplay.screen(start + SPLASH_TIME), Screen::Video);
}

#[test]
fn back_returns_to_the_list_and_stops_the_player_once() {
    let start = Instant::now();
    let mut autoplay = AutoPlay::new(items(), start);
    autoplay.play(2);
    autoplay.take_load();
    autoplay.report(Report::Started, start);
    autoplay.back();
    autoplay.back();
    assert!(autoplay.take_stop());
    assert!(!autoplay.take_stop());
    assert_eq!(autoplay.index(), 2);
    assert_eq!(autoplay.screen(start + SPLASH_TIME), Screen::List);
}

#[test]
fn on_the_list_reports_and_channel_keys_do_nothing() {
    let start = Instant::now();
    let mut autoplay = AutoPlay::new(items(), start);
    autoplay.report(Report::Ended, start);
    autoplay.report(Report::Failed("late".to_owned()), start);
    autoplay.next();
    autoplay.previous();
    assert_eq!(autoplay.take_load(), None);
    assert!(!autoplay.take_stop());
    assert_eq!(autoplay.screen(start + SPLASH_TIME), Screen::List);
}

#[test]
fn an_ended_item_is_followed_by_the_next_and_the_last_by_the_first() {
    let start = Instant::now();
    let mut autoplay = playing(start);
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
    let mut autoplay = playing(start);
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
    assert_eq!(autoplay.take_load(), Some(url("/srv/b.mp4")));
    assert_eq!(autoplay.screen(start + ERROR_TIME), Screen::Splash);
}

#[test]
fn next_and_previous_move_on_off_the_list_and_wrap() {
    let start = Instant::now();
    let mut autoplay = playing(start);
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
    let mut autoplay = playing(start);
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
    autoplay.tick(start + ERROR_TIME);
    assert_eq!(autoplay.take_load(), Some(url("/srv/b.mp4")));
}

#[test]
fn the_first_failure_asks_once_to_stop_the_player() {
    let start = Instant::now();
    let mut autoplay = playing(start);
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
    let mut autoplay = playing(start);
    autoplay.take_load();
    autoplay.report(Report::Failed("first".to_owned()), start);
    autoplay.next();
    assert!(!autoplay.take_stop());
    assert_eq!(autoplay.take_load(), Some(url("/srv/b.mp4")));
}

#[test]
fn a_playing_item_has_no_time_limit() {
    let start = Instant::now();
    let mut autoplay = playing(start);
    autoplay.take_load();
    autoplay.report(Report::Started, start);
    let later = start + Duration::from_hours(2);
    autoplay.tick(later);
    assert_eq!(autoplay.take_load(), None);
    assert_eq!(autoplay.screen(later), Screen::Video);
}

#[test]
fn the_items_after_the_kept_ones_can_be_replaced() {
    let mut autoplay = AutoPlay::new(items(), Instant::now());
    autoplay.play(2);
    let new = TestItem {
        title: "Title d".to_owned(),
        source: url("/srv/d.mp4"),
    };
    autoplay.replace_after(1, vec![new]);
    assert_eq!(
        autoplay.titles().collect::<Vec<_>>(),
        ["Title a", "Title d"]
    );
    assert_eq!(autoplay.index(), 1);
    autoplay.replace_after(1, Vec::new());
    assert_eq!(autoplay.titles().collect::<Vec<_>>(), ["Title a"]);
    assert_eq!(autoplay.index(), 0);
    autoplay.replace_after(0, Vec::new());
    assert_eq!(autoplay.titles().count(), 0);
}

#[test]
fn an_item_played_once_returns_to_the_list_after_its_end_or_error() {
    let start = Instant::now();
    let mut autoplay = playing(start);
    let start = start + SPLASH_TIME;
    autoplay.report(Report::Started, start);
    let stream = TestItem {
        title: "Stream".to_owned(),
        source: url("https://v/9.mp4"),
    };
    autoplay.play_once(stream.clone());
    assert_eq!(autoplay.take_load(), Some(url("https://v/9.mp4")));
    assert_eq!(autoplay.title(), "Stream");
    autoplay.next();
    autoplay.previous();
    assert_eq!(autoplay.take_load(), None, "no channel keys");
    autoplay.report(Report::Started, start);
    autoplay.report(Report::Ended, start);
    assert_eq!(autoplay.screen(start), Screen::List);
    assert_eq!((autoplay.index(), autoplay.title()), (0, "Title a"));
    autoplay.play_once(stream);
    autoplay.report(Report::Failed("gone".to_owned()), start);
    autoplay.tick(start + ERROR_TIME);
    assert_eq!(autoplay.screen(start + ERROR_TIME), Screen::List);
    assert_eq!(autoplay.take_load(), None);
}

#[test]
fn the_channel_is_the_current_item_but_not_one_played_on_its_own() {
    let mut autoplay = playing(Instant::now());
    assert_eq!(autoplay.channel(), Some(0));
    autoplay.next();
    assert_eq!(autoplay.channel(), Some(1));
    autoplay.play_once(TestItem {
        title: "Stream".to_owned(),
        source: url("https://v/9.mp4"),
    });
    assert_eq!(autoplay.channel(), None);
    autoplay.back();
    assert_eq!(autoplay.channel(), Some(1));
}

#[test]
fn only_an_item_that_loads_is_named_as_loading() {
    let start = Instant::now();
    let mut autoplay = AutoPlay::new(items(), start);
    assert_eq!(autoplay.loading(), None, "at the start");
    assert_eq!(autoplay.screen(start + SPLASH_TIME), Screen::List);
    assert_eq!(autoplay.loading(), None, "on the list");
    autoplay.play(0);
    assert_eq!(autoplay.loading(), Some("Title a"));
    autoplay.report(Report::Started, start);
    assert_eq!(autoplay.loading(), None, "on the video");
    autoplay.next();
    assert_eq!(autoplay.loading(), Some("Title b"));
    autoplay.report(Report::Failed("gone".to_owned()), start);
    assert_eq!(autoplay.loading(), None, "on the error");
    autoplay.play_once(TestItem {
        title: "Stream".to_owned(),
        source: url("https://v/9.mp4"),
    });
    assert_eq!(autoplay.loading(), Some("Stream"));
}
