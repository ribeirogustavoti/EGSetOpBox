// SPDX-License-Identifier: GPL-3.0-only
//! Auto-play of the test list (Chat Master D-160, D-188): order, timing and the screen to show.
//! Pure state with the time passed in, so it is tested without a player or a clock.

use std::time::{Duration, Instant};

use egsob_core::{TestItem, TestSource};

/// Shortest time the splash stays at start.
pub const SPLASH_TIME: Duration = Duration::from_secs(3);

/// How long an error stays on screen before the next item.
pub const ERROR_TIME: Duration = Duration::from_secs(10);

/// How long a live item plays before the next item (D-206).
pub const LIVE_TIME: Duration = Duration::from_mins(5);

/// What the TV shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Screen {
    /// The placeholder: at start and while an item loads.
    Splash,
    /// The video, with the window transparent.
    Video,
    /// The item's title and the reason it failed, on black.
    Error {
        /// Title of the failed item.
        title: String,
        /// Why it failed.
        reason: String,
    },
}

/// What the player reported about the current item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Report {
    /// The item was opened and plays.
    Started,
    /// The item played to its end.
    Ended,
    /// The item could not be opened or played, with the reason.
    Failed(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Phase {
    Loading,
    Playing { since: Instant },
    Failed { until: Instant, reason: String },
}

/// Plays the test items in order, one after the other, forever.
#[derive(Debug)]
pub struct AutoPlay {
    items: Vec<TestItem>,
    index: usize,
    phase: Phase,
    splash_until: Instant,
    pending: Option<TestSource>,
    stop: bool,
}

impl AutoPlay {
    /// Starts with the first item at `now`; `None` when `items` is empty.
    #[must_use]
    pub fn new(items: Vec<TestItem>, now: Instant) -> Option<Self> {
        let first = items.first()?.source.clone();
        Some(Self {
            items,
            index: 0,
            phase: Phase::Loading,
            splash_until: now + SPLASH_TIME,
            pending: Some(first),
            stop: false,
        })
    }

    /// The source to give the player now, once; `None` when nothing is to be loaded.
    pub fn take_load(&mut self) -> Option<TestSource> {
        self.pending.take()
    }

    /// Whether the player must be stopped now, once: after an item's first failure (D-205).
    pub fn take_stop(&mut self) -> bool {
        std::mem::take(&mut self.stop)
    }

    /// Records what the player reported at `now`. Failures reported while the error shows are
    /// ignored, so the error stays [`ERROR_TIME`] from the first one (D-205).
    pub fn report(&mut self, report: Report, now: Instant) {
        match report {
            Report::Started if self.phase == Phase::Loading => {
                self.phase = Phase::Playing { since: now };
            }
            Report::Started => {}
            Report::Ended => self.advance(),
            Report::Failed(_) if matches!(self.phase, Phase::Failed { .. }) => {}
            Report::Failed(reason) => {
                self.phase = Phase::Failed {
                    until: now + ERROR_TIME,
                    reason,
                };
                self.stop = true;
            }
        }
    }

    /// Moves to the next item once an error has been shown for [`ERROR_TIME`], or once a
    /// `live` item (a stream mpv cannot seek in, D-239) has played for [`LIVE_TIME`].
    pub fn tick(&mut self, now: Instant, live: bool) {
        let due = match &self.phase {
            Phase::Loading => false,
            Phase::Playing { since } => live && now >= *since + LIVE_TIME,
            Phase::Failed { until, .. } => now >= *until,
        };
        if due {
            self.advance();
        }
    }

    /// The screen to show at `now`.
    #[must_use]
    pub fn screen(&self, now: Instant) -> Screen {
        match &self.phase {
            Phase::Failed { reason, .. } => Screen::Error {
                title: self.title().to_owned(),
                reason: reason.clone(),
            },
            Phase::Playing { .. } if now >= self.splash_until => Screen::Video,
            Phase::Loading | Phase::Playing { .. } => Screen::Splash,
        }
    }

    /// Title of the current item.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.items[self.index].title
    }

    /// Skips to the next item (N), on any screen.
    pub fn next(&mut self) {
        self.advance();
    }

    /// Goes back to the previous item (P), on any screen; before the first comes the last.
    pub fn previous(&mut self) {
        self.index = (self.index + self.items.len() - 1) % self.items.len();
        self.load_current();
    }

    fn advance(&mut self) {
        self.index = (self.index + 1) % self.items.len();
        self.load_current();
    }

    fn load_current(&mut self) {
        self.phase = Phase::Loading;
        self.pending = Some(self.items[self.index].source.clone());
        self.stop = false;
    }
}

#[cfg(test)]
mod tests;
