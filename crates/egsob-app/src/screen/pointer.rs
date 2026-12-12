// SPDX-License-Identifier: GPL-3.0-only
//! When the mouse pointer hides (Chat Master D-251).

use std::time::{Duration, Instant};

/// How long the pointer stays after it last moved.
pub const POINTER_TIME: Duration = Duration::from_secs(3);

/// The time the pointer last moved, while it shows.
#[derive(Debug, Default)]
pub struct Pointer {
    moved: Option<Instant>,
}

impl Pointer {
    /// Records that the pointer moved at `now`; it shows.
    pub fn moved(&mut self, now: Instant) {
        self.moved = Some(now);
    }

    /// Whether the pointer must be hidden now, once: [`POINTER_TIME`] after it last moved.
    pub fn take_hide(&mut self, now: Instant) -> bool {
        let due = self.moved.is_some_and(|moved| now >= moved + POINTER_TIME);
        if due {
            self.moved = None;
        }
        due
    }
}

#[cfg(test)]
mod tests;
