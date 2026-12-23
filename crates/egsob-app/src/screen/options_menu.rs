// SPDX-License-Identifier: GPL-3.0-only
//! The options over the video (Chat Master D-429): the Options key opens them, the keys act
//! in them while they show, and a track picked plays at once (writes `subtitles: <track>`,
//! `subtitles: off` or `audio: <track>`).

use egsob_core::{
    Action, Listed, OptionsMenu, OptionsOutcome, Playback, Track, TrackKind, log, track_label,
};
use slint::{ModelRc, VecModel};

use super::State;
use crate::ui::{OptionsRow, OptionsView, Placeholder};

/// The options while they show, with the playing item's tracks as last read.
pub(super) struct Open {
    menu: OptionsMenu,
    tracks: Vec<Track>,
}

/// What `action` does with the options on the video (`on_video`): Options opens them unless
/// the guide shows; while they show, every key is theirs. True when the options took it.
pub(super) fn act(state: &mut State, playback: Playback, action: Action, on_video: bool) -> bool {
    if !on_video {
        state.options = None;
        return false;
    }
    let Some(open) = &mut state.options else {
        let opens = action == Action::Options && state.guide_grid.is_none();
        if opens {
            state.options = Some(Open {
                menu: OptionsMenu::default(),
                tracks: tracks(playback),
            });
            state.osd.hide();
        }
        return opens;
    };
    open.tracks = tracks(playback);
    let tracks = &open.tracks;
    match open.menu.act(action, Listed::new(tracks)) {
        OptionsOutcome::Close => state.options = None,
        OptionsOutcome::Select(kind, id) => {
            select(playback, tracks, kind, id);
            state.options = None;
        }
        // Stay: the focus may have moved
        _ => {}
    }
    true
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

/// Shows the options while they are open, with the tracks last read.
pub(super) fn show(window: &Placeholder, state: &State) {
    let Some(open) = &state.options else {
        window.set_options(OptionsView::default());
        return;
    };
    let (title, rows, focus) = open.menu.view(Listed::new(&open.tracks));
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
