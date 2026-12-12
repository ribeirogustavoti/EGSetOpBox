// SPDX-License-Identifier: GPL-3.0-only
//! What each tick does besides the screen: the mouse pointer, the OSD and the frame
//! statistics (Chat Master D-192, D-204, D-251).

use std::time::Instant;

use egsob_core::{Playback, log};
use slint::ComponentHandle;
use slint::platform::WindowEvent;

use super::State;
use crate::autoplay::Screen;
use crate::osd;
use crate::ui::Placeholder;

/// Hides the mouse pointer 3 s after it last moved (D-251): the window is told the pointer
/// left, so the renderer stops drawing it until it moves again.
pub(super) fn hide_pointer(window: &Placeholder, state: &mut State, now: Instant) {
    if state.pointer.take_hide(now) {
        window.window().dispatch_event(WindowEvent::PointerExited);
    }
}

/// Sets the OSD and pause-icon properties (D-192); they only show over the video. A live
/// stream shows LIVE even when mpv gives it a duration (D-239).
pub(super) fn show_osd(window: &Placeholder, state: &State, playback: Playback, now: Instant) {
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

/// Writes the frame-statistics lines (D-204) to stderr (journald).
pub(super) fn log_frames(state: &mut State, playback: Playback, screen: &Screen, now: Instant) {
    let showing = (*screen == Screen::Video).then(|| state.autoplay.title());
    let reading = showing.and_then(|_| playback.frame_stats());
    for line in state.frames.tick(now, showing, reading) {
        log::info(&line);
    }
}
