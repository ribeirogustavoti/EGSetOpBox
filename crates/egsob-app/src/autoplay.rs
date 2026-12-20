// SPDX-License-Identifier: GPL-3.0-only
//! Auto-play of the channel list (Chat Master D-188, D-250): order, timing and the screen to show;
//! and one stream played on its own (a Stremio stream from Home, D-345), after which the list
//! comes back. Pure state with the time passed in, so it is tested without a player or a
//! clock.

use std::time::{Duration, Instant};

use egsob_core::{TestItem, TestSource};

/// How long the splash stays at start, before the list.
pub const SPLASH_TIME: Duration = Duration::from_secs(3);

/// How long an error stays on screen before the next item.
pub const ERROR_TIME: Duration = Duration::from_secs(10);

/// How long after a protected channel was opened again it may be opened again once more.
pub const REOPEN_AGAIN: Duration = Duration::from_mins(5);

/// Why a protected channel that stops by itself failed.
const BROKEN_OFF: &str = "the channel's stream stopped";

/// What the TV shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Screen {
    /// The placeholder: at start and while an item loads.
    Splash,
    /// The channel list (D-250).
    List,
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
    Listing,
    Loading,
    Playing,
    Failed { until: Instant, reason: String },
}

/// Shows the list, then plays the picked item and the ones after it, in order, forever.
#[derive(Debug)]
pub struct AutoPlay {
    items: Vec<TestItem>,
    index: usize,
    phase: Phase,
    splash_until: Instant,
    pending: Option<TestSource>,
    stop: bool,
    /// The item played on its own, if one is.
    once: Option<TestItem>,
    /// When the current item was opened again, and whether that is still to be told.
    reopened: Option<Instant>,
    reopening: bool,
}

impl AutoPlay {
    /// Starts on the splash at `now`, then the list, which is empty when every add-on is
    /// disabled.
    #[must_use]
    pub fn new(items: Vec<TestItem>, now: Instant) -> Self {
        Self {
            items,
            index: 0,
            phase: Phase::Listing,
            splash_until: now + SPLASH_TIME,
            pending: None,
            stop: false,
            once: None,
            reopened: None,
            reopening: false,
        }
    }

    /// Plays `item` on its own (OK on a stream, D-345): when it ends, or its error has
    /// shown, the list comes back; channel up and down do nothing meanwhile.
    pub fn play_once(&mut self, item: TestItem) {
        self.phase = Phase::Loading;
        self.pending = Some(item.source.clone());
        self.stop = false;
        self.once = Some(item);
        self.reopened = None;
    }

    /// Plays item `index` (OK on the list, D-250); the last item when past the end.
    pub fn play(&mut self, index: usize) {
        self.index = index.min(self.items.len().saturating_sub(1));
        self.load_current();
    }

    /// The index of the current item in the channel list; `None` for an item played on its
    /// own.
    #[must_use]
    pub fn channel(&self) -> Option<usize> {
        self.once.is_none().then_some(self.index)
    }

    /// Goes back to the list (Back or Stop, D-250) and asks once to stop the player.
    pub fn back(&mut self) {
        if self.phase != Phase::Listing {
            self.phase = Phase::Listing;
            self.pending = None;
            self.stop = true;
        }
        self.once = None;
    }

    /// Index of the current item: the one to focus on the list after [`Self::back`].
    #[must_use]
    pub fn index(&self) -> usize {
        self.index
    }

    /// Keeps the first `kept` items and puts `items` after them (the add-ons' channels after
    /// one is enabled or disabled, D-289); the current item becomes the last one when it is
    /// gone.
    pub fn replace_after(&mut self, kept: usize, items: Vec<TestItem>) {
        self.items.truncate(kept);
        self.items.extend(items);
        self.index = self.index.min(self.items.len().saturating_sub(1));
    }

    /// Titles of all items, in order.
    pub fn titles(&self) -> impl Iterator<Item = &str> {
        self.items.iter().map(|item| item.title.as_str())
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
    /// ignored, so the error stays [`ERROR_TIME`] from the first one (D-205); reports on the
    /// list (a stopped item ending) are ignored too. A protected channel has no end: when it
    /// stops while it plays it is opened again, once in [`REOPEN_AGAIN`], else it failed
    /// (D-409).
    pub fn report(&mut self, report: Report, now: Instant) {
        let report = match report {
            Report::Ended if self.is_protected() => Report::Failed(BROKEN_OFF.to_owned()),
            report => report,
        };
        match report {
            _ if self.phase == Phase::Listing => {}
            Report::Started if self.phase == Phase::Loading => self.phase = Phase::Playing,
            Report::Started => {}
            Report::Ended => self.advance(),
            Report::Failed(_) if matches!(self.phase, Phase::Failed { .. }) => {}
            Report::Failed(_) if self.can_reopen(now) => {
                self.load_current();
                self.reopened = Some(now);
                self.reopening = true;
            }
            Report::Failed(reason) => {
                self.phase = Phase::Failed {
                    until: now + ERROR_TIME,
                    reason,
                };
                self.stop = true;
            }
        }
    }

    /// Whether the current item is a protected channel (RTBF Auvio's).
    fn is_protected(&self) -> bool {
        let item = self.once.as_ref().or_else(|| self.items.get(self.index));
        item.is_some_and(|item| item.source.uses_widevine())
    }

    /// Whether the current item is opened again when it stops at `now`.
    fn can_reopen(&self, now: Instant) -> bool {
        let rested = (self.reopened).is_none_or(|at| now >= at + REOPEN_AGAIN);
        self.phase == Phase::Playing && self.once.is_none() && self.is_protected() && rested
    }

    /// Whether the current item is being opened again, told once.
    pub fn take_reopening(&mut self) -> bool {
        std::mem::take(&mut self.reopening)
    }

    /// Moves to the next item once an error has been shown for [`ERROR_TIME`]. A playing item,
    /// live or not, has no time limit (D-253).
    pub fn tick(&mut self, now: Instant) {
        if let Phase::Failed { until, .. } = &self.phase
            && now >= *until
        {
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
            Phase::Listing if now >= self.splash_until => Screen::List,
            Phase::Playing => Screen::Video,
            Phase::Listing | Phase::Loading => Screen::Splash,
        }
    }

    /// Title of the current item.
    #[must_use]
    pub fn title(&self) -> &str {
        (self.once.as_ref())
            .or_else(|| self.items.get(self.index))
            .map_or("", |item| item.title.as_str())
    }

    /// Title of the item loading, while one is.
    #[must_use]
    pub fn loading(&self) -> Option<&str> {
        (self.phase == Phase::Loading).then(|| self.title())
    }

    /// Skips to the next item (channel up), on any screen but the splash and the list.
    pub fn next(&mut self) {
        if self.phase != Phase::Listing && self.once.is_none() {
            self.advance();
        }
    }

    /// Goes back to the previous item (channel down), on any screen but the splash and the
    /// list; before the first comes the last.
    pub fn previous(&mut self) {
        if self.phase != Phase::Listing && self.once.is_none() {
            let last = self.items.len().saturating_sub(1);
            self.index = self.index.checked_sub(1).unwrap_or(last);
            self.load_current();
        }
    }

    /// The next item, or the list after an item played on its own.
    fn advance(&mut self) {
        if self.once.is_some() {
            self.back();
            return;
        }
        self.index += 1;
        if self.index >= self.items.len() {
            self.index = 0;
        }
        self.load_current();
    }

    fn load_current(&mut self) {
        let Some(item) = self.items.get(self.index) else {
            self.back();
            return;
        };
        self.phase = Phase::Loading;
        self.pending = Some(item.source.clone());
        self.stop = false;
        self.reopened = None;
    }
}

#[cfg(test)]
mod tests;
