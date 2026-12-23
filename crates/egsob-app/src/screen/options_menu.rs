// SPDX-License-Identifier: GPL-3.0-only
//! The options over the video (Chat Master D-442, D-453): the Options, Subtitles and AUDIO
//! keys open them, the keys act
//! in them while they show, and a track picked plays at once (writes `subtitles: <track>`,
//! `subtitles: off` or `audio: <track>`). A film's subtitles' list starts the search online
//! (D-40), and one found there is fetched and then shown.

use egsob_core::{
    Action, Listed, OnlineSubtitle, OptionsMenu, OptionsOutcome, Playback, Speaker, Track,
    TrackKind, log, track_label,
};
use std::time::Instant;

use slint::{ModelRc, VecModel};

use super::State;
use super::watching::Watching;
use crate::ui::{OptionsRow, OptionsView, Placeholder};

/// The options while they show, with the playing item's tracks as last read.
pub(super) struct Open {
    menu: OptionsMenu,
    tracks: Vec<Track>,
}

/// What `action` does with the options on the video (`on_video`): Options, Subtitles, AUDIO,
/// or OK on the OSD's subtitles button, opens them unless the guide shows; while they show,
/// every key is theirs. True when the options or the button took it.
pub(super) fn act(state: &mut State, playback: Playback, action: Action, on_video: bool) -> bool {
    if !on_video {
        state.options = None;
        return false;
    }
    let Some(open) = &mut state.options else {
        let taken = if state.guide_grid.is_none() {
            closed(state, action)
        } else {
            None
        };
        let took = taken.is_some();
        if let Some(Closed::Open(menu)) = taken {
            state.options = Some(Open {
                menu,
                tracks: tracks(playback),
            });
            state.osd.hide();
        }
        return took;
    };
    open.tracks = tracks(playback);
    let (found, note) = online(state.watching.as_ref());
    let speakers = state.settings.speakers().list();
    let outcome = (open.menu).act(action, listed(&open.tracks, &found, &note, speakers));
    let on_subtitles = open.menu.on_subtitles();
    let store = state.settings.store();
    match outcome {
        OptionsOutcome::Output(speaker) => {
            state.settings.speakers().output(speaker);
            state.options = None;
        }
        OptionsOutcome::Close => state.options = None,
        OptionsOutcome::Select(kind, id) => {
            select(playback, &open.tracks, kind, id);
            state.options = None;
        }
        OptionsOutcome::Fetch(n) => {
            if let Some(watching) = &mut state.watching {
                watching.online.fetch(store, n);
            }
            state.options = None;
        }
        // Stay: the focus may have moved
        _ => {}
    }
    if let (true, Some(watching)) = (on_subtitles, &mut state.watching) {
        watching.search_subtitles(store);
    }
    true
}

/// The subtitles found online for the title watched, and the note under them; none for a
/// live channel.
fn online(watching: Option<&Watching>) -> (Vec<OnlineSubtitle>, String) {
    watching.map_or_else(Default::default, |watching| {
        (watching.online.found().to_vec(), watching.online.note())
    })
}

/// Reads the tracks again while the options show on the video (`on_video`), and shows
/// them; they close when the video goes.
pub(super) fn tick(window: &Placeholder, state: &mut State, playback: Playback, on_video: bool) {
    match &mut state.options {
        Some(open) if on_video => open.tracks = tracks(playback),
        _ => state.options = None,
    }
    show(window, state);
}

/// What a key does while the options are closed.
enum Closed {
    /// It opens these options.
    Open(OptionsMenu),
    /// It moved the focus of the OSD's subtitles button.
    Button,
}

/// What `action` does while the options are closed: it opens them (Options, Subtitles or
/// AUDIO, D-453, or OK on the OSD's subtitles button), or moves the button's focus (Down gives
/// it while the OSD shows, Up or Back take it away, D-442); `None` leaves the key to the video.
fn closed(state: &mut State, action: Action) -> Option<Closed> {
    if let Some(menu) = OptionsMenu::opened_by(action) {
        return Some(Closed::Open(menu));
    }
    let now = Instant::now();
    let (shown, on_button) = (state.osd.is_visible(now), state.osd.button_focused(now));
    let focus = match action {
        Action::Ok if on_button => return Some(Closed::Open(OptionsMenu::default())),
        Action::Down if shown && !on_button => true,
        Action::Up | Action::Back if on_button => false,
        _ => return None,
    };
    state.osd.focus_button(focus);
    state.osd.show(now);
    Some(Closed::Button)
}

/// Shows the options while they are open, with the tracks last read.
pub(super) fn show(window: &Placeholder, state: &State) {
    let Some(open) = &state.options else {
        window.set_options(OptionsView::default());
        return;
    };
    let (found, note) = online(state.watching.as_ref());
    let speakers = state.settings.speakers().list();
    let (title, rows, focus) = (open.menu).view(listed(&open.tracks, &found, &note, speakers));
    let rows: Vec<OptionsRow> = (rows.into_iter())
        .map(|row| OptionsRow {
            label: row.label.into(),
            value: row.value.into(),
            playing: row.playing,
        })
        .collect();
    window.set_options(OptionsView {
        visible: true,
        title: title.into(),
        rows: ModelRc::new(VecModel::from(rows)),
        focus: i32::try_from(focus).unwrap_or_default(),
    });
}

/// What the options list.
fn listed<'a>(
    tracks: &'a [Track],
    online: &'a [OnlineSubtitle],
    note: &'a str,
    speakers: &'a [Speaker],
) -> Listed<'a> {
    (Listed::new(tracks).with_online(online, note)).with_speakers(speakers)
}

/// The playing item's tracks; none, with a warning, when they cannot be read.
fn tracks(playback: Playback) -> Vec<Track> {
    playback.tracks().unwrap_or_else(|error| {
        log::warn(&format!("tracks: {error}"));
        Vec::new()
    })
}

/// Plays track `id` of `kind` of `tracks`, or no subtitle, and writes it.
fn select(playback: Playback, tracks: &[Track], kind: TrackKind, id: Option<i64>) {
    let what = match kind {
        TrackKind::Subtitle => "subtitles",
        TrackKind::Audio => "audio",
    };
    let name = (tracks.iter())
        .find(|track| Some(track.id) == id && track.kind == kind)
        .map_or_else(|| "off".to_owned(), track_label);
    match playback.select_track(kind, id) {
        Ok(()) => log::info(&format!("{what}: {name}")),
        Err(error) => log::warn(&format!("{what}: {error}")),
    }
}
