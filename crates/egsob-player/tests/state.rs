// SPDX-License-Identifier: GPL-3.0-only
//! Time, duration, pause state and track list against real libmpv (headless).

mod common;

use egsob_player::{Track, TrackKind};

#[test]
fn nothing_loaded_has_no_time_duration_or_tracks() {
    let player = common::headless();
    assert_eq!(player.time_pos(), None);
    assert_eq!(player.duration(), None);
    assert_eq!(player.tracks().unwrap(), Vec::<Track>::new());
}

#[test]
fn reports_time_and_duration_of_a_video() {
    let player = common::headless();
    player.load(common::TEST_VIDEO).unwrap();
    let duration = common::wait_for(|| player.duration());
    assert!(duration > 0.0, "duration {duration}");
    assert!(duration <= 10.0, "duration {duration}");
    let position = common::wait_for(|| player.time_pos());
    assert!((0.0..=10.0).contains(&position), "position {position}");
}

#[test]
fn reports_the_pause_state() {
    let player = common::headless();
    player.load(common::TEST_VIDEO).unwrap();
    assert!(!player.is_paused().unwrap());
    player.set_pause(true).unwrap();
    assert!(player.is_paused().unwrap());
}

#[test]
fn lists_the_audio_track_and_skips_video() {
    let player = common::headless();
    player.load(common::TEST_AUDIO).unwrap();
    let tracks = common::wait_for(|| player.tracks().ok().filter(|list| !list.is_empty()));
    assert_eq!(tracks.len(), 1);
    assert_eq!(tracks[0].kind, TrackKind::Audio);
    assert!(tracks[0].selected);

    player.load(common::TEST_VIDEO).unwrap();
    let tracks = common::wait_for(|| player.tracks().ok().filter(Vec::is_empty));
    assert_eq!(tracks, Vec::<Track>::new());
}
