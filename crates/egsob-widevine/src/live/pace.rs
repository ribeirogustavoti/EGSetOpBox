// SPDX-License-Identifier: GPL-3.0-only
//! Says in the journal when the pieces of a live stream come more slowly than they play
//! (Chat Master D-415): the player then runs out of them.

use std::time::{Duration, Instant};

/// The shortest time between two warnings.
const QUIET: Duration = Duration::from_mins(1);

/// How the pieces of one live stream come.
#[derive(Debug, Default)]
pub(super) struct Pace {
    warned: Option<Instant>,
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
}

#[cfg(test)]
mod tests;
