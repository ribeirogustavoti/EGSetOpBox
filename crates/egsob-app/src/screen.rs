// SPDX-License-Identifier: GPL-3.0-only
//! Runs auto-play every 250 ms, handles the keys and shows the screen (Chat Master D-188, D-191).

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;
use std::time::{Duration, Instant};

use egsob_core::{Playback, PlaybackEvent, TEST_MEDIA_PATH, load_test_media};
use slint::{ComponentHandle, Timer, TimerMode};

use crate::autoplay::{AutoPlay, Report, Screen};
use crate::frames::FrameLog;
use crate::loader::Loader;
use crate::osd::{self, Osd};
use crate::ui::{Placeholder, PlayerAction};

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

/// Starts auto-play of the test list on `playback`, handles the keys of `window` and shows
/// its screens there.
///
/// Keep the returned timer alive as long as the UI runs. If the test list cannot be read,
/// the error screen stays with the reason and nothing plays.
pub fn start(window: &Placeholder, playback: Playback) -> Timer {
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
    let keys = Rc::clone(&state);
    window.on_action(move |action| on_key(&mut keys.borrow_mut(), playback, action));
    let weak = window.as_weak();
    timer.start(TimerMode::Repeated, TICK, move || {
        if let Some(window) = weak.upgrade() {
            step(&mut state.borrow_mut(), playback, &window);
        }
    });
    timer
}

/// What a key does (Chat Master D-191): N/P on every screen, Space only on the video;
/// any key on the video shows the OSD.
fn on_key(state: &mut State, playback: Playback, action: PlayerAction) {
    let now = Instant::now();
    let on_video = state.autoplay.screen(now) == Screen::Video;
    match action {
        PlayerAction::NextItem => state.autoplay.next(),
        PlayerAction::PreviousItem => state.autoplay.previous(),
        PlayerAction::PlayPause if on_video => toggle_pause(playback),
        _ => {
            if on_video && let Some(seconds) = seek_seconds(action) {
                seek(playback, seconds);
            }
        }
    }
    if on_video {
        state.osd.show(now);
    }
}

/// The seek step of a key (D-164): ±10 s on Left/Right, ±30 s on Down/Up.
fn seek_seconds(action: PlayerAction) -> Option<f64> {
    match action {
        PlayerAction::BackSmall => Some(-10.0),
        PlayerAction::ForwardSmall => Some(10.0),
        PlayerAction::BackLarge => Some(-30.0),
        PlayerAction::ForwardLarge => Some(30.0),
        _ => None,
    }
}

/// Seeks by `seconds` in an item with a duration; live streams are not seeked (D-165, D-239).
fn seek(playback: Playback, seconds: f64) {
    if playback.is_live() || playback.duration().is_none() {
        return;
    }
    if let Err(error) = playback.seek_relative(seconds) {
        eprintln!("egsob: seek: {error}");
    }
}

/// Pauses a playing video, or resumes a paused one.
fn toggle_pause(playback: Playback) {
    let toggled = playback
        .is_paused()
        .and_then(|paused| playback.set_pause(!paused));
    if let Err(error) = toggled {
        eprintln!("egsob: pause: {error}");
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
