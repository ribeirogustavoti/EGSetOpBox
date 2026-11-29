// SPDX-License-Identifier: GPL-3.0-only
//! Pause, seek, position and duration through core (TV player, nothing loaded).

use egsob_core::Playback;

#[test]
fn nothing_loaded_has_no_position_or_duration() {
    let playback = Playback::start().unwrap();
    assert_eq!(playback.position(), None);
    assert_eq!(playback.duration(), None);
}

#[test]
fn pause_can_be_set_and_read() {
    let playback = Playback::start().unwrap();
    assert!(!playback.is_paused().unwrap());
    playback.set_pause(true).unwrap();
    assert!(playback.is_paused().unwrap());
    playback.set_pause(false).unwrap();
    assert!(!playback.is_paused().unwrap());
}

#[test]
fn seek_without_media_fails() {
    let playback = Playback::start().unwrap();
    assert!(playback.seek_relative(10.0).is_err());
}
