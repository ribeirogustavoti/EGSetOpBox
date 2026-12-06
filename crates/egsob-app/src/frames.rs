// SPDX-License-Identifier: GPL-3.0-only
//! Frame-statistics lines for the journal (Chat Master D-204): one every 10 s while the video
//! shows, and a summary when it stops showing.

use std::time::{Duration, Instant};

use egsob_core::FrameStats;

/// Time between two frame-statistics lines.
pub const LINE_TIME: Duration = Duration::from_secs(10);

/// Frames dropped by the decoder and by the video output.
#[derive(Debug, Default, Clone, Copy)]
struct Drops {
    decoder: i64,
    output: i64,
}

/// The item whose video shows.
#[derive(Debug)]
struct Shown {
    title: String,
    since: Instant,
    next_line: Instant,
    last: Option<FrameStats>,
    line: Drops,
    total: Drops,
}

/// Counts the dropped frames of the item whose video shows and writes its lines.
#[derive(Debug, Default)]
pub struct FrameLog {
    shown: Option<Shown>,
}

impl FrameLog {
    /// Records one tick at `now`: `showing` is the title of the item whose video shows, or
    /// `None`; `stats` is the player's reading. Returns the lines to write, without the
    /// `egsob: ` prefix.
    pub fn tick(
        &mut self,
        now: Instant,
        showing: Option<&str>,
        stats: Option<FrameStats>,
    ) -> Vec<String> {
        let Some(title) = showing else {
            return self
                .shown
                .take()
                .map(|shown| summary(&shown, now))
                .into_iter()
                .collect();
        };
        let shown = self.shown.get_or_insert_with(|| Shown {
            title: title.to_owned(),
            since: now,
            next_line: now + LINE_TIME,
            last: None,
            line: Drops::default(),
            total: Drops::default(),
        });
        if let Some(stats) = stats {
            count(shown, stats);
        }
        if now < shown.next_line {
            return Vec::new();
        }
        let text = line(shown);
        shown.line = Drops::default();
        shown.next_line = now + LINE_TIME;
        vec![text]
    }
}

/// Adds the drops since the last reading; a counter that went back counts from 0.
fn count(shown: &mut Shown, stats: FrameStats) {
    if let Some(last) = shown.last {
        let decoder = since(last.decoder_dropped, stats.decoder_dropped);
        let output = since(last.output_dropped, stats.output_dropped);
        shown.line.decoder += decoder;
        shown.line.output += output;
        shown.total.decoder += decoder;
        shown.total.output += output;
    }
    shown.last = Some(stats);
}

/// Drops between two readings of one counter.
fn since(last: i64, now: i64) -> i64 {
    if now >= last { now - last } else { now }
}

/// `frames: <title>: decoder-dropped <n>, vo-dropped <n>, fps <f>`
fn line(shown: &Shown) -> String {
    let fps = match shown.last.and_then(|stats| stats.fps) {
        Some(fps) => format!("{fps:.2}"),
        None => "-".to_owned(),
    };
    format!(
        "frames: {}: decoder-dropped {}, vo-dropped {}, fps {fps}",
        shown.title, shown.line.decoder, shown.line.output
    )
}

/// `frames summary: <title>: played <s> s, decoder-dropped <n>, vo-dropped <n>`
fn summary(shown: &Shown, now: Instant) -> String {
    format!(
        "frames summary: {}: played {} s, decoder-dropped {}, vo-dropped {}",
        shown.title,
        now.duration_since(shown.since).as_secs(),
        shown.total.decoder,
        shown.total.output
    )
}

#[cfg(test)]
mod tests;
