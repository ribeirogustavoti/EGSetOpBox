// SPDX-License-Identifier: GPL-3.0-only
//! Pause, seek, position, duration, live state, stop, frame statistics and mpv's log level
//! through core (TV player, nothing loaded).

use egsob_core::{Picture, Playback};

#[test]
fn nothing_loaded_has_no_position_or_duration_and_is_not_live() {
    let playback = Playback::start().unwrap();
    assert_eq!(playback.position(), None);
    assert_eq!(playback.duration(), None);
    assert!(!playback.is_live());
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

#[test]
fn stop_without_media_succeeds() {
    let playback = Playback::start().unwrap();
    playback.stop().unwrap();
}

#[test]
fn nothing_loaded_has_no_frame_stats() {
    let playback = Playback::start().unwrap();
    assert_eq!(playback.frame_stats(), None);
}

#[test]
fn the_box_levels_set_mpvs_level() {
    let playback = Playback::start().unwrap();
    for level in ["error", "warn", "info", "debug"] {
        playback.set_log_level(level).unwrap();
    }
    assert!(playback.set_log_level("loud").is_err());
}

#[test]
fn the_video_goes_to_a_corner_and_back() {
    let playback = Playback::start().unwrap();
    let corner = Picture {
        x: 1400,
        y: 40,
        width: 480,
        height: 270,
    };
    playback.show_in(Some(corner), (1920, 1080)).unwrap();
    playback.show_in(None, (1920, 1080)).unwrap();
    assert!(playback.show_in(Some(corner), (1280, 720)).is_err());
}
