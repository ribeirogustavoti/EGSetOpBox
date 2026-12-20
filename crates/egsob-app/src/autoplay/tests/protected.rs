// SPDX-License-Identifier: GPL-3.0-only
//! Protected channels that stop by themselves (Chat Master D-409), with fake time.

use std::time::{Duration, Instant};

use egsob_core::{TestItem, TestSource, WidevineStream};

use super::super::{AutoPlay, BROKEN_OFF, ERROR_TIME, REOPEN_AGAIN, Report, Screen};
use super::url;

fn protected() -> TestSource {
    TestSource::Widevine(WidevineStream {
        manifest: "https://a/m.mpd".to_owned(),
        licence: "https://a/licence".to_owned(),
    })
}

/// A protected channel that loads, and a film after it.
fn loading() -> AutoPlay {
    let item = |title: &str, source| TestItem {
        title: title.to_owned(),
        source,
    };
    let items = vec![item("Live", protected()), item("Film", url("/srv/b.mp4"))];
    let mut autoplay = AutoPlay::new(items, Instant::now());
    autoplay.play(0);
    assert_eq!(autoplay.take_load(), Some(protected()));
    autoplay
}

fn failed(reason: &str) -> Report {
    Report::Failed(reason.to_owned())
}

fn error(reason: &str) -> Screen {
    Screen::Error {
        title: "Live".to_owned(),
        reason: reason.to_owned(),
    }
}

/// The channel, which loads, plays and stops with `report` at `now`, loads again.
fn stops_and_reopens(autoplay: &mut AutoPlay, report: Report, now: Instant) {
    autoplay.report(Report::Started, now);
    assert_eq!(autoplay.screen(now), Screen::Video);
    assert!(!autoplay.take_reopening());
    autoplay.report(report, now);
    assert_eq!(autoplay.loading(), Some("Live"));
    assert_eq!(autoplay.take_load(), Some(protected()));
    assert!(autoplay.take_reopening(), "said");
    assert!(!autoplay.take_reopening(), "once");
    assert!(!autoplay.take_stop());
}

#[test]
fn one_that_ends_or_fails_while_it_plays_loads_again() {
    for report in [Report::Ended, failed("gone")] {
        stops_and_reopens(&mut loading(), report, Instant::now());
    }
}

#[test]
fn one_that_stops_again_within_five_minutes_shows_why_then_the_next_loads() {
    let start = Instant::now();
    let again = start + REOPEN_AGAIN.saturating_sub(Duration::from_millis(1));
    assert_eq!(BROKEN_OFF, "the channel's stream stopped");
    for (report, reason) in [(Report::Ended, BROKEN_OFF), (failed("gone"), "gone")] {
        let mut autoplay = loading();
        stops_and_reopens(&mut autoplay, Report::Ended, start);
        autoplay.report(Report::Started, start);
        autoplay.report(report, again);
        assert_eq!(autoplay.screen(again), error(reason));
        assert!(autoplay.take_stop());
        assert!(!autoplay.take_reopening());
        autoplay.tick(again + ERROR_TIME.saturating_sub(Duration::from_millis(1)));
        assert_eq!(autoplay.take_load(), None);
        autoplay.tick(again + ERROR_TIME);
        assert_eq!(autoplay.take_load(), Some(url("/srv/b.mp4")));
    }
}

#[test]
fn one_that_cannot_be_opened_again_shows_why() {
    let start = Instant::now();
    let mut autoplay = loading();
    stops_and_reopens(&mut autoplay, Report::Ended, start);
    autoplay.report(failed("refused"), start);
    assert_eq!(autoplay.screen(start), error("refused"));
    assert!(!autoplay.take_reopening());
}

#[test]
fn after_five_minutes_it_is_opened_again_once_more() {
    let start = Instant::now();
    let mut autoplay = loading();
    stops_and_reopens(&mut autoplay, Report::Ended, start);
    stops_and_reopens(&mut autoplay, Report::Ended, start + REOPEN_AGAIN);
}

#[test]
fn picking_the_channel_again_starts_the_count_again() {
    let start = Instant::now();
    let mut autoplay = loading();
    stops_and_reopens(&mut autoplay, Report::Ended, start);
    autoplay.back();
    autoplay.play(0);
    assert_eq!(autoplay.take_load(), Some(protected()));
    stops_and_reopens(&mut autoplay, Report::Ended, start);
}

#[test]
fn one_that_does_not_open_shows_its_reason_at_once() {
    let start = Instant::now();
    let mut autoplay = loading();
    autoplay.report(failed("refused"), start);
    assert_eq!(autoplay.screen(start), error("refused"));
    assert_eq!(autoplay.take_load(), None);
    assert!(!autoplay.take_reopening());
}
