// SPDX-License-Identifier: GPL-3.0-only
//! A channel number typed with the number keys (Chat Master D-307): up to 3 digits, taken
//! 2 s after the last one or at the third; an unknown number is shown for 2 s.

use std::time::{Duration, Instant};

/// How long after the last digit the number is taken, and an unknown one shown.
pub const WAIT: Duration = Duration::from_secs(2);

/// The most digits of a number.
const MAX_DIGITS: usize = 3;

/// The digits typed so far, and the unknown number shown.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Digits {
    typed: String,
    last: Option<Instant>,
    unknown: Option<(u32, Instant)>,
}

impl Digits {
    /// Adds `digit`, typed at `now`; the number at the third digit.
    pub fn push(&mut self, digit: u8, now: Instant) -> Option<u32> {
        self.typed.push(char::from(b'0' + digit.min(9)));
        self.last = Some(now);
        self.unknown = None;
        if self.typed.len() < MAX_DIGITS {
            return None;
        }
        self.take()
    }

    /// The number once [`WAIT`] has passed since the last digit.
    pub fn take_due(&mut self, now: Instant) -> Option<u32> {
        let due = self.last.is_some_and(|last| now >= last + WAIT);
        if due { self.take() } else { None }
    }

    /// Shows that no channel has `number`, from `now` for [`WAIT`].
    pub fn unknown(&mut self, number: u32, now: Instant) {
        self.unknown = Some((number, now));
    }

    /// What the screen shows at `now`: the digits typed, `No channel <n>`, or nothing.
    pub fn text(&self, now: Instant) -> String {
        match self.unknown {
            Some((number, since)) if now < since + WAIT => format!("No channel {number}"),
            _ => self.typed.clone(),
        }
    }

    fn take(&mut self) -> Option<u32> {
        self.last = None;
        std::mem::take(&mut self.typed).parse().ok()
    }
}

#[cfg(test)]
mod tests;
