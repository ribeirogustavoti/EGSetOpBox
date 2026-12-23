// SPDX-License-Identifier: GPL-3.0-only
//! The options over the video (Chat Master D-442, D-453): a menu with Subtitles and Audio, each
//! opening the list of the playing item's tracks of that kind, the subtitles' with those found
//! online, and Audio output, the TV or a paired Bluetooth speaker (M8). Pure, with the tracks
//! and speakers passed in, so it is tested without a player.

#[cfg(test)]
mod tests;

use crate::action::Action;
use crate::languages::{Language, language};
use crate::playback::{Track, TrackKind};
use crate::speakers::Speaker;
use crate::subtitles::OnlineSubtitle;

/// The rows on screen at most.
pub const OPTIONS_ROWS: usize = 8;

/// A list the menu opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Page {
    Tracks(TrackKind),
    Output,
}

/// The Options key's menu, top to bottom.
const MENU: &[Page] = &[
    Page::Tracks(TrackKind::Subtitle),
    Page::Tracks(TrackKind::Audio),
    Page::Output,
];

/// The AUDIO key's menu: the sound only (D-453).
const SOUND: &[Page] = &[Page::Tracks(TrackKind::Audio), Page::Output];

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

/// What the lists show: the playing item's tracks, on the subtitles those found online and a
/// note (`Searching…`, or why there are no more), and the speakers for the output.
#[derive(Debug, Clone, Copy, Default)]
pub struct Listed<'a> {
    tracks: &'a [Track],
    online: &'a [OnlineSubtitle],
    note: &'a str,
    speakers: &'a [Speaker],
}

impl<'a> Listed<'a> {
    /// The lists of `tracks`, with nothing found online and no speaker.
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

    /// The same lists, the output's with `speakers`.
    #[must_use]
    pub fn with_speakers(self, speakers: &'a [Speaker]) -> Self {
        Self { speakers, ..self }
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
    /// Play the sound on speaker `n` of those listed, or on the TV with `None`; the options
    /// close.
    Output(Option<usize>),
}

/// The menu's rows, the page shown and its focused row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OptionsMenu {
    /// The menu's rows; none when the Subtitles key opened the list straight away.
    menu: &'static [Page],
    /// The list shown; `None` on the menu.
    page: Option<Page>,
    focus: usize,
}

impl Default for OptionsMenu {
    /// The Options key's menu.
    fn default() -> Self {
        Self {
            menu: MENU,
            page: None,
            focus: 0,
        }
    }
}

/// One row of a list.
enum Choice<'a> {
    Off,
    Track(&'a Track),
    Online(usize, &'a OnlineSubtitle),
    Note(&'a str),
    Tv,
    Speaker(usize, &'a Speaker),
}

impl OptionsMenu {
    /// The options a key opens (D-453): Options the whole menu, Subtitles the subtitles' list,
    /// AUDIO a menu with Audio and Audio output; `None` for another action.
    #[must_use]
    pub fn opened_by(action: Action) -> Option<Self> {
        let (menu, page) = match action {
            Action::Options => (MENU, None),
            Action::Subtitles => (&[][..], Some(Page::Tracks(TrackKind::Subtitle))),
            Action::Audio => (SOUND, None),
            _ => return None,
        };
        Some(Self {
            menu,
            page,
            focus: 0,
        })
    }

    /// Does `action` with `listed` (D-442): Up/Down move, OK opens a list or picks a track,
    /// Back goes up to the menu and then closes (at once on a list without a menu), and
    /// Options, Subtitles or AUDIO closes.
    pub fn act(&mut self, action: Action, listed: Listed<'_>) -> OptionsOutcome {
        let rows = self.rows(listed).len();
        match action {
            Action::Up => self.focus = self.focus.saturating_sub(1),
            Action::Down => self.focus = (self.focus + 1).min(rows.saturating_sub(1)),
            Action::Ok => return self.ok(listed),
            Action::Back => match self.page.take() {
                Some(page) if !self.menu.is_empty() => {
                    self.focus = self.menu.iter().position(|p| *p == page).unwrap_or(0);
                }
                _ => return OptionsOutcome::Close,
            },
            Action::Options | Action::Subtitles | Action::Audio => return OptionsOutcome::Close,
            _ => {}
        }
        OptionsOutcome::Stay
    }

    /// Whether the subtitles' list shows.
    #[must_use]
    pub fn on_subtitles(&self) -> bool {
        self.page == Some(Page::Tracks(TrackKind::Subtitle))
    }

    /// The panel's title, its rows on screen and the focus among them.
    #[must_use]
    pub fn view(&self, listed: Listed<'_>) -> (&'static str, Vec<OptionsRow>, usize) {
        let rows = self.rows(listed);
        let top = (self.focus + 1).saturating_sub(OPTIONS_ROWS);
        let title = match self.page {
            None if self.menu == SOUND => "Sound",
            None => "Options",
            Some(page) => page_name(page),
        };
        let shown = rows.into_iter().skip(top).take(OPTIONS_ROWS).collect();
        (title, shown, self.focus - top)
    }

    fn ok(&mut self, listed: Listed<'_>) -> OptionsOutcome {
        let Some(page) = self.page else {
            self.page = self.menu.get(self.focus).copied();
            self.focus = 0;
            return OptionsOutcome::Stay;
        };
        let kind = match page {
            Page::Tracks(kind) => kind,
            Page::Output => TrackKind::Audio,
        };
        match choices(page, listed).into_iter().nth(self.focus) {
            Some(Choice::Off) => OptionsOutcome::Select(kind, None),
            Some(Choice::Track(track)) => OptionsOutcome::Select(kind, Some(track.id)),
            Some(Choice::Online(n, _)) => OptionsOutcome::Fetch(n),
            Some(Choice::Tv) => OptionsOutcome::Output(None),
            Some(Choice::Speaker(n, _)) => OptionsOutcome::Output(Some(n)),
            Some(Choice::Note(_)) | None => OptionsOutcome::Stay,
        }
    }

    fn rows(&self, listed: Listed<'_>) -> Vec<OptionsRow> {
        let tracks = listed.tracks;
        let Some(page) = self.page else {
            return self
                .menu
                .iter()
                .map(|page| menu_row(*page, listed))
                .collect();
        };
        let connected = listed.speakers.iter().any(|speaker| speaker.connected);
        let row = |label: String, value: String, playing| OptionsRow {
            label,
            value,
            playing,
        };
        (choices(page, listed).into_iter())
            .map(|choice| match choice {
                Choice::Off => {
                    let on = tracks
                        .iter()
                        .any(|t| t.kind == TrackKind::Subtitle && t.selected);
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
                Choice::Tv => row("TV".to_owned(), String::new(), !connected),
                Choice::Speaker(_, speaker) => {
                    row(speaker.name.clone(), String::new(), speaker.connected)
                }
            })
            .collect()
    }
}

/// The list of `page`: subtitles start with Off, then each track, then those found online
/// and the note; the output has the TV, then the paired speakers.
fn choices(page: Page, listed: Listed<'_>) -> Vec<Choice<'_>> {
    let kind = match page {
        Page::Tracks(kind) => kind,
        Page::Output => {
            let paired = (listed.speakers.iter().enumerate()).filter(|(_, s)| s.paired);
            let speakers = paired.map(|(n, speaker)| Choice::Speaker(n, speaker));
            return std::iter::once(Choice::Tv).chain(speakers).collect();
        }
    };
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

/// The name of `page`, in the menu and as its list's title.
fn page_name(page: Page) -> &'static str {
    match page {
        Page::Tracks(TrackKind::Subtitle) => "Subtitles",
        Page::Tracks(TrackKind::Audio) => "Audio",
        Page::Output => "Audio output",
    }
}

/// The menu's row of `page`, with the track playing or `Off`, or the speaker connected or
/// `TV`.
fn menu_row(page: Page, listed: Listed<'_>) -> OptionsRow {
    let value = match page {
        Page::Tracks(kind) => {
            let playing = (listed.tracks.iter()).find(|t| t.kind == kind && t.selected);
            playing.map_or_else(|| "Off".to_owned(), track_label)
        }
        Page::Output => {
            let speaker = listed.speakers.iter().find(|speaker| speaker.connected);
            speaker.map_or_else(|| "TV".to_owned(), |speaker| speaker.name.clone())
        }
    };
    OptionsRow {
        label: page_name(page).to_owned(),
        value,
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
