// SPDX-License-Identifier: GPL-3.0-only
//! The live keys (Chat Master D-437): they act only on the video of a channel; Previous
//! channel goes back to the channel that played before.

use std::time::Instant;

use egsob_core::Action;

use super::{State, list_screen};
use crate::autoplay::Screen;

/// Whether `action` is a live key on `screen` where it does nothing: anywhere but the video
/// of a channel.
pub(super) fn ignores(state: &State, screen: &Screen, action: Action) -> bool {
    let live = *screen == Screen::Video && state.autoplay.channel().is_some();
    matches!(action, Action::PreviousChannel | Action::Info) && !live
}

/// Plays the channel that played before, if any, at `now`.
pub(super) fn go_back(state: &mut State, now: Instant) {
    if let Some(number) = state.zapped.previous() {
        list_screen::go_to(state, number, false, now);
    }
}

/// The numbers of the channel that plays and of the one before it.
#[derive(Debug, Default)]
pub(super) struct Zapped {
    current: Option<u32>,
    previous: Option<u32>,
}

impl Zapped {
    /// Channel `number` starts: the one that played becomes the previous one.
    pub(super) fn played(&mut self, number: u32) {
        if self.current != Some(number) {
            self.previous = self.current.replace(number);
        }
    }

    /// The number of the channel that played before, if any.
    pub(super) fn previous(&self) -> Option<u32> {
        self.previous
    }
}

#[cfg(test)]
mod tests;
