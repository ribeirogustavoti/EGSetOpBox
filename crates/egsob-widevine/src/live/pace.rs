// SPDX-License-Identifier: GPL-3.0-only
//! Says in the journal when the pieces of a live stream come more slowly than they play
//! (Chat Master D-415): the player then runs out of them; and, every 10 s, how many came
//! and how long they took on average (D-436).

use std::time::{Duration, Instant};

/// The shortest time between two warnings.
const QUIET: Duration = Duration::from_mins(1);

/// The time between two summaries.
const SUMMARY: Duration = Duration::from_secs(10);

/// How the pieces of one live stream come.
#[derive(Debug, Default)]
pub(super) struct Pace {
    warned: Option<Instant>,
    /// When the pieces counted began, and how many came, with their download and decryption
    /// times.
    since: Option<Instant>,
    pieces: u32,
    download: Duration,
    decryption: Duration,
}

impl Pace {
    /// The warning for a piece that was ready at `now`, if it needs one: it plays for
    /// `length`, and took `download` and then `decryption` to get.
    pub(super) fn warning(
        &mut self,
        now: Instant,
        length: Duration,
        download: Duration,
        decryption: Duration,
    ) -> Option<String> {
        let quiet = (self.warned).is_some_and(|at| now.duration_since(at) < QUIET);
        if download + decryption <= length || quiet {
            return None;
        }
        self.warned = Some(now);
        Some(format!(
            "{:.1} s to get {:.1} s: download {:.1} s, decryption {:.1} s",
            (download + decryption).as_secs_f64(),
            length.as_secs_f64(),
            download.as_secs_f64(),
            decryption.as_secs_f64()
        ))
    }

    /// Writes the warning and the summary, if they are due, for the video or audio piece
    /// that was ready at `now`: it plays for `length`, and took `times`, download then
    /// decryption, to get.
    pub(super) fn note(
        &mut self,
        now: Instant,
        length: Duration,
        times: (Duration, Duration),
        video: bool,
    ) {
        let (download, decryption) = times;
        if let Some(slow) = self.warning(now, length, download, decryption) {
            warn(&slow, video);
        }
        if let Some(summary) = self.summary(now, download, decryption) {
            sum_up(&summary, video);
        }
    }

    /// The summary once 10 s have passed since the first piece counted, at `now`, with the
    /// piece that took `download` and then `decryption`; the count then starts again.
    pub(super) fn summary(
        &mut self,
        now: Instant,
        download: Duration,
        decryption: Duration,
    ) -> Option<String> {
        let since = *self.since.get_or_insert(now);
        self.pieces += 1;
        self.download += download;
        self.decryption += decryption;
        if now.duration_since(since) < SUMMARY {
            return None;
        }
        let pieces = self.pieces;
        let line = format!(
            "{pieces} pieces, download avg {:.2} s, decryption avg {:.2} s",
            (self.download / pieces).as_secs_f64(),
            (self.decryption / pieces).as_secs_f64()
        );
        *self = Self {
            warned: self.warned,
            ..Self::default()
        };
        Some(line)
    }
}

/// Writes the warning `slow` for the video or audio.
fn warn(slow: &str, video: bool) {
    tracing::warn!("Widevine live: {slow} (video: {video})");
}

/// Writes the pieces' `summary` for the video or audio.
fn sum_up(summary: &str, video: bool) {
    tracing::info!("widevine: {summary} (video: {video})");
}

#[cfg(test)]
mod tests;
