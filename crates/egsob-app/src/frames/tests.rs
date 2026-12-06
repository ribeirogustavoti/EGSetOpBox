// SPDX-License-Identifier: GPL-3.0-only
//! Frame-statistics lines, with fake time and readings.

use std::time::{Duration, Instant};

use egsob_core::FrameStats;

use super::{FrameLog, LINE_TIME};

fn stats(decoder_dropped: i64, output_dropped: i64, fps: Option<f64>) -> FrameStats {
    FrameStats {
        decoder_dropped,
        output_dropped,
        fps,
    }
}

fn at(start: Instant, seconds: u64) -> Instant {
    start + Duration::from_secs(seconds)
}

#[test]
fn nothing_is_written_while_no_video_shows() {
    let mut log = FrameLog::default();
    let start = Instant::now();
    assert_eq!(log.tick(start, None, None), Vec::<String>::new());
    assert_eq!(
        log.tick(at(start, 20), None, Some(stats(1, 1, None))),
        Vec::<String>::new()
    );
}

#[test]
fn a_line_every_ten_seconds_with_the_drops_of_those_seconds() {
    let mut log = FrameLog::default();
    let start = Instant::now();
    assert_eq!(
        log.tick(start, Some("A"), Some(stats(4, 4, None))),
        Vec::<String>::new()
    );
    assert_eq!(
        log.tick(at(start, 5), Some("A"), Some(stats(6, 7, Some(30.0)))),
        Vec::<String>::new()
    );
    assert_eq!(
        log.tick(
            start + LINE_TIME,
            Some("A"),
            Some(stats(9, 11, Some(29.97)))
        ),
        ["frames: A: decoder-dropped 5, vo-dropped 7, fps 29.97"]
    );
    assert_eq!(
        log.tick(at(start, 15), Some("A"), Some(stats(10, 11, Some(30.0)))),
        Vec::<String>::new()
    );
    assert_eq!(
        log.tick(at(start, 20), Some("A"), Some(stats(10, 11, Some(30.0)))),
        ["frames: A: decoder-dropped 1, vo-dropped 0, fps 30.00"]
    );
}

#[test]
fn a_summary_when_the_video_stops_showing() {
    let mut log = FrameLog::default();
    let start = Instant::now();
    log.tick(start, Some("A"), Some(stats(0, 0, None)));
    log.tick(at(start, 10), Some("A"), Some(stats(2, 3, None)));
    log.tick(at(start, 12), Some("A"), Some(stats(3, 5, None)));
    assert_eq!(
        log.tick(at(start, 12), None, None),
        ["frames summary: A: played 12 s, decoder-dropped 3, vo-dropped 5"]
    );
    assert_eq!(log.tick(at(start, 13), None, None), Vec::<String>::new());
}

#[test]
fn a_counter_that_goes_back_counts_from_zero() {
    let mut log = FrameLog::default();
    let start = Instant::now();
    log.tick(start, Some("A"), Some(stats(10, 10, None)));
    log.tick(at(start, 5), Some("A"), Some(stats(2, 1, None)));
    assert_eq!(
        log.tick(start + LINE_TIME, Some("A"), Some(stats(3, 1, None))),
        ["frames: A: decoder-dropped 3, vo-dropped 1, fps -"]
    );
}

#[test]
fn each_item_starts_from_zero() {
    let mut log = FrameLog::default();
    let start = Instant::now();
    log.tick(start, Some("A"), Some(stats(0, 0, None)));
    log.tick(at(start, 5), Some("A"), Some(stats(4, 4, None)));
    log.tick(at(start, 6), None, None);
    log.tick(at(start, 7), Some("B"), Some(stats(4, 4, None)));
    assert_eq!(
        log.tick(at(start, 9), None, None),
        ["frames summary: B: played 2 s, decoder-dropped 0, vo-dropped 0"]
    );
}
