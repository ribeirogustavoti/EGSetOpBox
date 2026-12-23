// SPDX-License-Identifier: GPL-3.0-only
//! The options over the video (Chat Master D-429): what a row shows, what an action asks of
//! the app, and a track's name.

#[cfg(test)]
mod tests;

use crate::languages::{Language, language};
use crate::playback::{Track, TrackKind};

/// The rows on screen at most.
pub const OPTIONS_ROWS: usize = 8;

/// One row as the panel shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OptionsRow {
    /// Its name.
    pub label: String,
    /// What it is set to, or a track's title.
    pub value: String,
    /// Whether it is the track playing.
    pub playing: bool,
}

/// What an action in the options asks of the app; more may come.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum OptionsOutcome {
    /// The focus may have moved.
    Stay,
    /// The options close.
    Close,
    /// Play track `id` of the kind, or none with `None`; the options close.
    Select(TrackKind, Option<i64>),
}

/// A track's name: its language in that language, its tag as it is, or `Track <id>`.
#[must_use]
pub fn track_label(track: &Track) -> String {
    let Some(tag) = track.language.as_deref() else {
        return format!("Track {}", track.id);
    };
    match language(tag) {
        Some(Language::PortugueseBrazil) => "Português (Brasil)",
        Some(Language::Portuguese) => "Português",
        Some(Language::English) => "English",
        Some(Language::French) => "Français",
        Some(Language::Dutch) => "Nederlands",
        None => return tag.to_owned(),
    }
    .to_owned()
}
