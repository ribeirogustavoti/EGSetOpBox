// SPDX-License-Identifier: GPL-3.0-only
//! The choice, over the stream list, to resume a movie or an episode where it was left or
//! to start it over (Chat Master D-335).

use egsob_core::Action;

use super::{Outcome, Play, by, step};
use crate::screen::watching::hms;

/// `Start over`'s line.
pub const START_OVER: &str = "Start over";

/// The stream picked, where its movie or episode was left, and the focused line.
#[derive(Debug, Clone, PartialEq)]
pub struct Resume {
    play: Play,
    at: f64,
    focus: usize,
}

impl Resume {
    /// Offers to resume `play` at `at` seconds, the focus on `Resume from`.
    pub fn new(play: Play, at: f64) -> Self {
        Self { play, at, focus: 0 }
    }

    /// `Resume from <h:mm:ss>` and `Start over`, the focused one and the first on screen.
    pub fn lines(&self) -> (Vec<String>, usize, usize) {
        let resume = format!("Resume from {}", hms(self.at));
        (vec![resume, START_OVER.to_owned()], self.focus, 0)
    }

    /// What `action` does: Up/Down move, OK plays from where it was left or from the start;
    /// `None` when Back closes the choice.
    pub fn act(&mut self, action: Action) -> Option<Outcome> {
        match action {
            Action::Up | Action::Down => self.focus = step(self.focus, by(action), 2),
            Action::Ok => {
                let mut play = self.play.clone();
                play.start = (self.focus == 0).then_some(self.at);
                return Some(Outcome::Play(play));
            }
            Action::Back => return None,
            _ => {}
        }
        Some(Outcome::Stay)
    }
}
