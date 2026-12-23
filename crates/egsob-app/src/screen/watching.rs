// SPDX-License-Identifier: GPL-3.0-only
//! The position of a stream played on its own, saved as its movie's or episode's (Chat
//! Master D-335): every 10 s while the video shows, when Back or Stop leaves it (writes
//! `progress: <title> at <h:mm:ss>` or `watched: <title>`), and as watched when it ends.
//! A resumed one starts where it was left (writes `resume: <title> from <h:mm:ss>`), and
//! its subtitle turns on by itself when the sound is in a language the viewer does not read
//! (D-29).

use std::time::Instant;

use egsob_core::{Playback, SAVE_EVERY, Saved, Store, TrackKind, Watch, log};

use super::State;
use super::list_screen::unix_now;
use crate::autoplay::Report;

mod online;

/// The movie or episode playing, where to start it until it started, when its position is
/// saved next, and its subtitles found online.
pub(super) struct Watching {
    watch: Watch,
    start: Option<f64>,
    next_save: Instant,
    pub(super) online: online::Online,
}

impl Watching {
    /// `watch` starts playing at `now`, from `start` seconds or from the start.
    pub(super) fn new(watch: Watch, start: Option<f64>, now: Instant) -> Self {
        Self {
            watch,
            start,
            next_save: now + SAVE_EVERY,
            online: online::Online::default(),
        }
    }

    /// Starts searching its subtitles online with `store`'s key and add-ons, once.
    pub(super) fn search_subtitles(&mut self, store: Option<&Store>) {
        self.online.search(store, &self.watch);
    }
}

/// Takes the subtitles found online; once the video shows, a resumed title goes to where it
/// was left; then its position is saved every 10 s.
pub(super) fn tick(state: &mut State, playback: Playback, video: bool, now: Instant) {
    let Some(watching) = &mut state.watching else {
        return;
    };
    watching.online.poll(playback);
    if video {
        resume(watching, playback);
    }
    if video && now >= watching.next_save {
        watching.next_save = now + SAVE_EVERY;
        save(state.settings.store(), &watching.watch, playback);
    }
}

/// Saves the position when Back or Stop leaves the stream, and writes where it was left.
pub(super) fn stop(state: &mut State, playback: Playback) {
    let Some(watching) = state.watching.take() else {
        return;
    };
    let title = &watching.watch.title;
    match save(state.settings.store(), &watching.watch, playback) {
        Some((Saved::Progress, position)) => {
            log::info(&format!("progress: {title} at {}", hms(position)));
        }
        Some((Saved::Watched, _)) => log::info(&format!("watched: {title}")),
        Some((Saved::Nothing, _)) | None => {}
    }
}

/// What the player reported: once it started, the subtitle in the viewer's order turns
/// on when the sound is in another language (D-29); at the end the title is watched; after
/// a failure nothing more is saved.
pub(super) fn report(state: &mut State, playback: Playback, report: &Report) {
    let watching = match report {
        Report::Started if state.watching.is_some() => return auto_subtitle(playback),
        Report::Started => return,
        Report::Ended | Report::Failed(_) => state.watching.take(),
    };
    let (Some(watching), Report::Ended) = (watching, report) else {
        return;
    };
    let Some(store) = state.settings.store() else {
        return;
    };
    match store.mark_watched(&watching.watch, unix_now()) {
        Ok(()) => log::info(&format!("watched: {}", watching.watch.title)),
        Err(error) => log::warn(&format!("watched: {error}")),
    }
}

/// Turns on the subtitle [`egsob_core::auto_subtitle`] picks, if any, and writes
/// `subtitles: <language> (auto)`.
fn auto_subtitle(playback: Playback) {
    let tracks = match playback.tracks() {
        Ok(tracks) => tracks,
        Err(error) => return log::warn(&format!("subtitles: {error}")),
    };
    let Some(id) = egsob_core::auto_subtitle(&tracks) else {
        return;
    };
    let language = (tracks.iter())
        .find(|track| track.id == id && track.kind == TrackKind::Subtitle)
        .and_then(|track| track.language.clone())
        .unwrap_or_default();
    match playback.select_track(TrackKind::Subtitle, Some(id)) {
        Ok(()) => log::info(&format!("subtitles: {language} (auto)")),
        Err(error) => log::warn(&format!("subtitles: {error}")),
    }
}

/// Seeks `watching` to where it was left, once.
fn resume(watching: &mut Watching, playback: Playback) {
    let Some(at) = watching.start.take() else {
        return;
    };
    let title = &watching.watch.title;
    match playback.seek_to(at) {
        Ok(()) => log::info(&format!("resume: {title} from {}", hms(at))),
        Err(error) => log::warn(&format!("resume: {error}")),
    }
}

/// `h:mm:ss`, e.g. `0:04:12` (D-335).
pub(super) fn hms(seconds: f64) -> String {
    let seconds = std::time::Duration::try_from_secs_f64(seconds).map_or(0, |d| d.as_secs());
    let (hours, minutes, seconds) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    format!("{hours}:{minutes:02}:{seconds:02}")
}

/// Saves where `watch` plays in `store`; what was saved and the position, `None` without
/// a store or a position (a warning when it cannot be written).
fn save(store: Option<&Store>, watch: &Watch, playback: Playback) -> Option<(Saved, f64)> {
    let position = playback.position()?;
    let saved = store?.save_progress(watch, position, playback.duration(), unix_now());
    match saved {
        Ok(saved) => Some((saved, position)),
        Err(error) => {
            log::warn(&format!("progress: {error}"));
            None
        }
    }
}
