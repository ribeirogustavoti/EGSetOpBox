// SPDX-License-Identifier: GPL-3.0-only
//! Runs auto-play every 250 ms, handles the keys and shows the screen (Chat Master D-188, D-191).

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;
use std::time::{Duration, Instant};

use egsob_core::{
    Action, Playback, PlaybackEvent, Remote, RemoteEvent, TEST_MEDIA_PATH, load_test_media,
};
use slint::{ComponentHandle, Timer, TimerMode};

use crate::autoplay::{AutoPlay, Report, Screen};
use crate::frames::FrameLog;
use crate::loader::Loader;
use crate::osd::{self, Osd};
use crate::ui::Placeholder;

mod keys;

/// How often the player is polled and the screen updated.
const TICK: Duration = Duration::from_millis(250);

/// Auto-play, the loader, the OSD and the frame statistics, shared by the timer and the key
/// callback.
struct State {
    autoplay: AutoPlay,
    loader: Loader,
    osd: Osd,
    frames: FrameLog,
}

/// Starts auto-play of the test list on `playback`, handles the keys of `window` and the
/// events of `remote`, and shows its screens there.
///
/// Keep the returned timer alive as long as the UI runs. If the test list cannot be read,
/// the error screen stays with the reason, nothing plays and the remote is dropped.
pub fn start(window: &Placeholder, playback: Playback, remote: Remote) -> Timer {
    let timer = Timer::default();
    let items = match load_test_media(Path::new(TEST_MEDIA_PATH)) {
        Ok(items) => items,
        Err(error) => {
            eprintln!("egsob: test list {TEST_MEDIA_PATH}: {error}");
            let reason = error.to_string();
            show(
                window,
                &Screen::Error {
                    title: "Test list".to_owned(),
                    reason,
                },
            );
            return timer;
        }
    };
    let Some(autoplay) = AutoPlay::new(items, Instant::now()) else {
        return timer;
    };
    let state = Rc::new(RefCell::new(State {
        autoplay,
        loader: Loader::default(),
        osd: Osd::default(),
        frames: FrameLog::default(),
    }));
    let key_state = Rc::clone(&state);
    window.on_action(move |key| on_key(&mut key_state.borrow_mut(), playback, keys::action(key)));
    let remote_state = Rc::clone(&state);
    window.on_remote(move || {
        while let Some(event) = remote.try_next() {
            on_remote(&mut remote_state.borrow_mut(), playback, event);
        }
    });
    let weak = window.as_weak();
    timer.start(TimerMode::Repeated, TICK, move || {
        if let Some(window) = weak.upgrade() {
            step(&mut state.borrow_mut(), playback, &window);
        }
    });
    timer
}

/// What a remote event does: an action as a key (D-248); TV standby pauses the player
/// (D-249).
fn on_remote(state: &mut State, playback: Playback, event: RemoteEvent) {
    match event {
        RemoteEvent::Action(action) => on_key(state, playback, Some(action)),
        RemoteEvent::Standby => keys::set_pause(playback, true),
    }
}

/// What a key or remote action does (Chat Master D-191, D-248): channel up/down on every
/// screen, the player actions only on the video; any key on the video shows the OSD.
/// `None` is a key without an action.
fn on_key(state: &mut State, playback: Playback, action: Option<Action>) {
    let now = Instant::now();
    let on_video = state.autoplay.screen(now) == Screen::Video;
    match action {
        Some(Action::ChannelUp) => state.autoplay.next(),
        Some(Action::ChannelDown) => state.autoplay.previous(),
        Some(action) if on_video => keys::play(playback, action),
        _ => {}
    }
    if on_video {
        state.osd.show(now);
    }
}

/// One tick: passes the player's events on, stops a failed item, starts the next item when
/// due (after an error, or a live item's 5 minutes), loads a resolved live stream, shows the
/// screen and the OSD, and writes the frame statistics.
fn step(state: &mut State, playback: Playback, window: &Placeholder) {
    let now = Instant::now();
    let autoplay = &mut state.autoplay;
    while let Some(event) = playback.next_event() {
        let report = report(event);
        if report == Report::Started {
            eprintln!("egsob: {}", playing_line(autoplay.title()));
        }
        autoplay.report(report, now);
    }
    if autoplay.take_stop()
        && let Err(error) = playback.stop()
    {
        eprintln!("egsob: stop: {error}");
    }
    autoplay.tick(now, playback.is_live());
    if let Some(source) = autoplay.take_load()
        && let Err(reason) = state.loader.start(source, playback)
    {
        autoplay.report(Report::Failed(reason), now);
    }
    if let Err(reason) = state.loader.poll(playback) {
        autoplay.report(Report::Failed(reason), now);
    }
    let screen = autoplay.screen(now);
    if screen != Screen::Video {
        state.osd.hide();
    }
    show(window, &screen);
    show_osd(window, state, playback, now);
    log_frames(state, playback, &screen, now);
}

/// Writes the frame-statistics lines (D-204) to stderr (journald).
fn log_frames(state: &mut State, playback: Playback, screen: &Screen, now: Instant) {
    let showing = (*screen == Screen::Video).then(|| state.autoplay.title());
    let reading = showing.and_then(|_| playback.frame_stats());
    for line in state.frames.tick(now, showing, reading) {
        eprintln!("egsob: {line}");
    }
}

/// Sets the OSD and pause-icon properties (D-192); they only show over the video. A live
/// stream shows LIVE even when mpv gives it a duration (D-239).
fn show_osd(window: &Placeholder, state: &State, playback: Playback, now: Instant) {
    let visible = state.osd.is_visible(now);
    let paused = playback.is_paused().unwrap_or(false);
    window.set_osd_visible(visible);
    window.set_pause_icon_visible(paused && !visible);
    if visible {
        let duration = playback.duration().filter(|_| !playback.is_live());
        let content = osd::content(playback.position(), duration);
        window.set_osd_title(state.autoplay.title().into());
        window.set_osd_live(content.live);
        window.set_osd_paused(paused);
        window.set_osd_progress(content.progress);
        window.set_osd_time(content.time_text.into());
    }
}

/// The journal line for an item that starts playing (Chat Master D-236).
fn playing_line(title: &str) -> String {
    format!("playing: {title}")
}

/// Turns core's event into auto-play's report; failures also go to stderr (journald).
fn report(event: PlaybackEvent) -> Report {
    match event {
        PlaybackEvent::Started => Report::Started,
        PlaybackEvent::Ended => Report::Ended,
        PlaybackEvent::Failed(error) => {
            eprintln!("egsob: playback failed: {error}");
            Report::Failed(error.to_string())
        }
    }
}

/// Sets the window's properties for `screen`.
fn show(window: &Placeholder, screen: &Screen) {
    let (video, title, reason) = match screen {
        Screen::Splash => (false, "", ""),
        Screen::Video => (true, "", ""),
        Screen::Error { title, reason } => (false, title.as_str(), reason.as_str()),
    };
    window.set_video_visible(video);
    window.set_error_title(title.into());
    window.set_error_reason(reason.into());
}

#[cfg(test)]
mod tests;
