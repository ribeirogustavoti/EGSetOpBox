// SPDX-License-Identifier: GPL-3.0-only
//! Keyboard keys as actions, and what an action does on the video (Chat Master D-248, D-308,
//! D-311).

use egsob_core::{Action, Playback, log};

use crate::ui::KeyAction;

/// The action of a keyboard key (D-248); `None` for a key without one.
pub fn action(key: KeyAction) -> Option<Action> {
    match key {
        KeyAction::Up => Some(Action::Up),
        KeyAction::Down => Some(Action::Down),
        KeyAction::Left => Some(Action::Left),
        KeyAction::Right => Some(Action::Right),
        KeyAction::Ok => Some(Action::Ok),
        KeyAction::Back => Some(Action::Back),
        KeyAction::PlayPause => Some(Action::PlayPause),
        KeyAction::ChannelUp => Some(Action::ChannelUp),
        KeyAction::ChannelDown => Some(Action::ChannelDown),
        KeyAction::Favourite => Some(Action::Favourite),
        KeyAction::Guide => Some(Action::Guide),
        KeyAction::PreviousChannel => Some(Action::PreviousChannel),
        KeyAction::Info => Some(Action::Info),
        KeyAction::Options => Some(Action::Options),
        KeyAction::Other => None,
    }
}

/// Writes `key: <action> (<source>)` for a key with an action (Chat Master D-436).
pub fn log_key(action: Option<Action>, source: &str) {
    if let Some(action) = action {
        log::info(&format!("key: {} ({source})", action.name()));
    }
}

/// Does `action` on the video: OK and play/pause toggle the pause, play and pause set it,
/// the arrows, fast forward and rewind seek; other actions do nothing.
pub fn play(playback: Playback, action: Action) {
    match action {
        Action::Ok | Action::PlayPause => toggle_pause(playback),
        Action::Play => set_pause(playback, false),
        Action::Pause => set_pause(playback, true),
        _ => {
            if let Some(seconds) = seek_seconds(action) {
                seek(playback, seconds);
            }
        }
    }
}

/// The seek step of an action (D-164, D-248): ±10 s on Left/Right, ±30 s on Down/Up and on
/// rewind/fast forward.
fn seek_seconds(action: Action) -> Option<f64> {
    match action {
        Action::Left => Some(-10.0),
        Action::Right => Some(10.0),
        Action::Down | Action::Rewind => Some(-30.0),
        Action::Up | Action::FastForward => Some(30.0),
        _ => None,
    }
}

/// Seeks by `seconds` in an item with a duration; live streams are not seeked (D-165, D-239).
fn seek(playback: Playback, seconds: f64) {
    if playback.is_live() || playback.duration().is_none() {
        return;
    }
    if let Err(error) = playback.seek_relative(seconds) {
        log::warn(&format!("seek: {error}"));
    }
}

/// Pauses a playing video, or resumes a paused one.
fn toggle_pause(playback: Playback) {
    let toggled = playback
        .is_paused()
        .and_then(|paused| playback.set_pause(!paused));
    if let Err(error) = toggled {
        log::warn(&format!("pause: {error}"));
    }
}

/// Pauses the video when `paused` is true, resumes it otherwise.
pub fn set_pause(playback: Playback, paused: bool) {
    if let Err(error) = playback.set_pause(paused) {
        log::warn(&format!("pause: {error}"));
    }
}

#[cfg(test)]
mod tests;
