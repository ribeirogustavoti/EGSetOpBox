// SPDX-License-Identifier: GPL-3.0-only
//! What each tick does besides the screen: the mouse pointer and the frame statistics
//! (Chat Master D-204, D-251).

use std::time::Instant;

use egsob_core::{Playback, log};
use slint::ComponentHandle;
use slint::platform::WindowEvent;

use super::State;
use crate::autoplay::Screen;
use crate::ui::Placeholder;

/// Hides the mouse pointer 3 s after it last moved (D-251): the window is told the pointer
/// left, so the renderer stops drawing it until it moves again.
pub(super) fn hide_pointer(window: &Placeholder, state: &mut State, now: Instant) {
    if state.pointer.take_hide(now) {
        window.window().dispatch_event(WindowEvent::PointerExited);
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
