// SPDX-License-Identifier: GPL-3.0-only
//! The options over the video (Chat Master D-429): a menu with Subtitles and Audio, each
//! opening the list of the playing item's tracks of that kind, the subtitles' with those found
//! online. Pure, with the tracks passed in, so it is tested without a player.

#[cfg(test)]
mod tests;

use crate::action::Action;
use crate::languages::{Language, language};
use crate::playback::{Track, TrackKind};
use crate::subtitles::OnlineSubtitle;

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

/// What the lists show: the playing item's tracks and, on the subtitles, those found online
/// and a note (`Searching…`, or why there are no more).
#[derive(Debug, Clone, Copy, Default)]
pub struct Listed<'a> {
    tracks: &'a [Track],
    online: &'a [OnlineSubtitle],
    note: &'a str,
}

impl<'a> Listed<'a> {
    /// The lists of `tracks`, with nothing found online.
    #[must_use]
    pub fn new(tracks: &'a [Track]) -> Self {
        Self {
            tracks,
            ..Self::default()
        }
    }

    /// The same lists, the subtitles' with `online` and `note` under them.
    #[must_use]
    pub fn with_online(self, online: &'a [OnlineSubtitle], note: &'a str) -> Self {
        Self {
            online,
            note,
            ..self
        }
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
    /// Fetch and show subtitle `n` of those found online; the options close.
    Fetch(usize),
}

/// The page shown and its focused row.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OptionsMenu {
    /// The list of tracks of this kind; `None` on the menu.
    page: Option<TrackKind>,
    focus: usize,
}

/// One row of a list.
enum Choice<'a> {
    Off,
    Track(&'a Track),
    Online(usize, &'a OnlineSubtitle),
    Note(&'a str),
}

impl OptionsMenu {
    /// Does `action` with `listed` (D-429): Up/Down move, OK opens a list or picks a track,
    /// Back goes up to the menu and then closes, Options closes.
    pub fn act(&mut self, action: Action, listed: Listed<'_>) -> OptionsOutcome {
        let rows = self.rows(listed).len();
        match action {
            Action::Up => self.focus = self.focus.saturating_sub(1),
            Action::Down => self.focus = (self.focus + 1).min(rows.saturating_sub(1)),
            Action::Ok => return self.ok(listed),
            Action::Back => match self.page.take() {
                Some(kind) => self.focus = MENU.iter().position(|k| *k == kind).unwrap_or(0),
                None => return OptionsOutcome::Close,
            },
            Action::Options => return OptionsOutcome::Close,
            _ => {}
        }
        OptionsOutcome::Stay
    }

    /// Whether the subtitles' list shows.
    #[must_use]
    pub fn on_subtitles(&self) -> bool {
        self.page == Some(TrackKind::Subtitle)
    }

    /// The panel's title, its rows on screen and the focus among them.
    #[must_use]
    pub fn view(&self, listed: Listed<'_>) -> (&'static str, Vec<OptionsRow>, usize) {
        let rows = self.rows(listed);
        let top = (self.focus + 1).saturating_sub(OPTIONS_ROWS);
        let title = match self.page {
            None => "Options",
            Some(TrackKind::Subtitle) => "Subtitles",
            Some(TrackKind::Audio) => "Audio",
        };
        let shown = rows.into_iter().skip(top).take(OPTIONS_ROWS).collect();
        (title, shown, self.focus - top)
    }

    fn ok(&mut self, listed: Listed<'_>) -> OptionsOutcome {
        let Some(kind) = self.page else {
            self.page = MENU.get(self.focus).copied();
            self.focus = 0;
            return OptionsOutcome::Stay;
        };
        match choices(kind, listed).into_iter().nth(self.focus) {
            Some(Choice::Off) => OptionsOutcome::Select(kind, None),
            Some(Choice::Track(track)) => OptionsOutcome::Select(kind, Some(track.id)),
            Some(Choice::Online(n, _)) => OptionsOutcome::Fetch(n),
            Some(Choice::Note(_)) | None => OptionsOutcome::Stay,
        }
    }

    fn rows(&self, listed: Listed<'_>) -> Vec<OptionsRow> {
        let tracks = listed.tracks;
        let Some(kind) = self.page else {
            return MENU.iter().map(|kind| menu_row(*kind, tracks)).collect();
        };
        let row = |label: String, value: String, playing| OptionsRow {
            label,
            value,
            playing,
        };
        (choices(kind, listed).into_iter())
            .map(|choice| match choice {
                Choice::Off => {
                    let on = tracks.iter().any(|t| t.kind == kind && t.selected);
                    row("Off".to_owned(), String::new(), !on)
                }
                Choice::Track(track) => row(
                    track_label(track),
                    track.title.clone().unwrap_or_default(),
                    track.selected,
                ),
                Choice::Online(_, found) => {
                    row(language_name(&found.language), found.label.clone(), false)
                }
                Choice::Note(note) => row(note.to_owned(), String::new(), false),
            })
            .collect()
    }
}

/// The list of `kind`: subtitles start with Off, then each track, then those found online
/// and the note.
fn choices(kind: TrackKind, listed: Listed<'_>) -> Vec<Choice<'_>> {
    let subtitles = kind == TrackKind::Subtitle;
    let off = subtitles.then_some(Choice::Off);
    let tracks = (listed.tracks.iter())
        .filter(|track| track.kind == kind)
        .map(Choice::Track);
    let online = (listed.online.iter().enumerate())
        .filter(|_| subtitles)
        .map(|(n, found)| Choice::Online(n, found));
    let note = (subtitles && !listed.note.is_empty()).then_some(Choice::Note(listed.note));
    off.into_iter()
        .chain(tracks)
        .chain(online)
        .chain(note)
        .collect()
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
    track
        .language
        .as_deref()
        .map_or_else(|| format!("Track {}", track.id), language_name)
}

/// The name of language `tag` in that language, or the tag as it is.
fn language_name(tag: &str) -> String {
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
