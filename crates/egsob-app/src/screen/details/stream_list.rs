// SPDX-License-Identifier: GPL-3.0-only
//! The streams found and their filter (Chat Master D-482, D-488): `All`, then each add-on
//! that gave streams, in the streams' order; Left and Right change it, Up and Down move in
//! the streams it shows.

use egsob_core::{Action, StreamChoice};

use super::step;

/// The filter that shows every stream.
pub const ALL: &str = "All";

/// The streams, the add-ons that gave them, the filter (0 for `All`) and the focused one
/// of those shown.
#[derive(Debug, Clone, PartialEq)]
pub struct StreamList {
    streams: Vec<StreamChoice>,
    addons: Vec<String>,
    filter: usize,
    at: usize,
}

impl StreamList {
    /// `streams`, all shown, the first focused.
    pub fn new(streams: Vec<StreamChoice>) -> Self {
        let mut addons: Vec<String> = Vec::new();
        for stream in &streams {
            if !addons.contains(&stream.addon) {
                addons.push(stream.addon.clone());
            }
        }
        Self {
            streams,
            addons,
            filter: 0,
            at: 0,
        }
    }

    /// The streams the filter shows, in their order.
    pub fn shown(&self) -> impl Iterator<Item = &StreamChoice> {
        let addon = self
            .filter
            .checked_sub(1)
            .and_then(|at| self.addons.get(at));
        (self.streams.iter()).filter(move |stream| addon.is_none_or(|name| &stream.addon == name))
    }

    /// The focused stream.
    pub fn focused(&self) -> Option<&StreamChoice> {
        self.shown().nth(self.at)
    }

    /// The focused one of those shown.
    pub fn at(&self) -> usize {
        self.at
    }

    /// The filter as the list's top shows it, e.g. `‹ All ›` or `‹ Torrentio ›`.
    pub fn filter(&self) -> String {
        let name = self
            .filter
            .checked_sub(1)
            .and_then(|at| self.addons.get(at));
        format!("‹ {} ›", name.map_or(ALL, String::as_str))
    }

    /// Up/Down move in the streams shown; Left/Right change the filter, stopping at its
    /// ends, and focus its first stream.
    pub fn act(&mut self, action: Action) {
        match action {
            Action::Up => self.at = step(self.at, -1, self.shown().count()),
            Action::Down => self.at = step(self.at, 1, self.shown().count()),
            Action::Left | Action::Right => {
                let by = if action == Action::Left { -1 } else { 1 };
                self.filter = step(self.filter, by, self.addons.len() + 1);
                self.at = 0;
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests;
