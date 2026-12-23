// SPDX-License-Identifier: GPL-3.0-only
//! The options over the video (Chat Master D-429): a menu with Subtitles and Audio, each
//! opening the list of the playing item's tracks of that kind. Pure, with the tracks passed
//! in, so it is tested without a player.

#[cfg(test)]
mod tests;

use crate::action::Action;
use crate::languages::{Language, language};
use crate::playback::{Track, TrackKind};

/// The rows on screen at most.
pub const OPTIONS_ROWS: usize = 8;

/// The menu's rows, top to bottom.
const MENU: [TrackKind; 2] = [TrackKind::Subtitle, TrackKind::Audio];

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

/// What the lists show: the playing item's tracks.
#[derive(Debug, Clone, Copy, Default)]
pub struct Listed<'a> {
    tracks: &'a [Track],
}

impl<'a> Listed<'a> {
    /// The lists of `tracks`.
    #[must_use]
    pub fn new(tracks: &'a [Track]) -> Self {
        Self { tracks }
    }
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

/// The page shown and its focused row.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OptionsMenu {
    /// The list of tracks of this kind; `None` on the menu.
    page: Option<TrackKind>,
    focus: usize,
}

impl OptionsMenu {
    /// Does `action` with `listed` (D-429): Up/Down move, OK opens a list or picks a track,
    /// Back goes up to the menu and then closes, Options closes.
    pub fn act(&mut self, action: Action, listed: Listed<'_>) -> OptionsOutcome {
        let tracks = listed.tracks;
        let rows = self.rows(tracks).len();
        match action {
            Action::Up => self.focus = self.focus.saturating_sub(1),
            Action::Down => self.focus = (self.focus + 1).min(rows.saturating_sub(1)),
            Action::Ok => return self.ok(tracks),
            Action::Back => match self.page.take() {
                Some(kind) => self.focus = MENU.iter().position(|k| *k == kind).unwrap_or(0),
                None => return OptionsOutcome::Close,
            },
            Action::Options => return OptionsOutcome::Close,
            _ => {}
        }
        OptionsOutcome::Stay
    }

    /// The panel's title, its rows on screen and the focus among them.
    #[must_use]
    pub fn view(&self, listed: Listed<'_>) -> (&'static str, Vec<OptionsRow>, usize) {
        let rows = self.rows(listed.tracks);
        let top = (self.focus + 1).saturating_sub(OPTIONS_ROWS);
        let title = match self.page {
            None => "Options",
            Some(TrackKind::Subtitle) => "Subtitles",
            Some(TrackKind::Audio) => "Audio",
        };
        let shown = rows.into_iter().skip(top).take(OPTIONS_ROWS).collect();
        (title, shown, self.focus - top)
    }

    fn ok(&mut self, tracks: &[Track]) -> OptionsOutcome {
        match self.page {
            None => {
                self.page = MENU.get(self.focus).copied();
                self.focus = 0;
                OptionsOutcome::Stay
            }
            Some(kind) => {
                let mut ids = choices(kind, tracks).into_iter().map(|(id, _)| id);
                ids.nth(self.focus)
                    .map_or(OptionsOutcome::Stay, |id| OptionsOutcome::Select(kind, id))
            }
        }
    }

    fn rows(&self, tracks: &[Track]) -> Vec<OptionsRow> {
        let Some(kind) = self.page else {
            return MENU.iter().map(|kind| menu_row(*kind, tracks)).collect();
        };
        (choices(kind, tracks).into_iter())
            .map(|(_, track)| match track {
                Some(track) => OptionsRow {
                    label: track_label(track),
                    value: track.title.clone().unwrap_or_default(),
                    playing: track.selected,
                },
                None => OptionsRow {
                    label: "Off".to_owned(),
                    value: String::new(),
                    playing: !tracks.iter().any(|t| t.kind == kind && t.selected),
                },
            })
            .collect()
    }
}

/// The list of `kind`: subtitles start with Off (`None`), then each track.
fn choices(kind: TrackKind, tracks: &[Track]) -> Vec<(Option<i64>, Option<&Track>)> {
    let off = (kind == TrackKind::Subtitle).then_some((None, None));
    let listed = (tracks.iter())
        .filter(|track| track.kind == kind)
        .map(|track| (Some(track.id), Some(track)));
    off.into_iter().chain(listed).collect()
}

/// The menu's row of `kind`, with the track playing, or `Off`.
fn menu_row(kind: TrackKind, tracks: &[Track]) -> OptionsRow {
    let playing = tracks.iter().find(|t| t.kind == kind && t.selected);
    OptionsRow {
        label: match kind {
            TrackKind::Subtitle => "Subtitles",
            TrackKind::Audio => "Audio",
        }
        .to_owned(),
        value: playing.map_or_else(|| "Off".to_owned(), track_label),
        playing: false,
    }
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
