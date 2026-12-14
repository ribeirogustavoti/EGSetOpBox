// SPDX-License-Identifier: GPL-3.0-only
//! Player creation and commands against real libmpv (headless).

mod common;

use egsob_player::{Player, PlayerConfig};

#[test]
fn tv_config_uses_libmpv_and_alsa() {
    let config = PlayerConfig::tv();
    assert_eq!(config.video_output, "libmpv");
    assert_eq!(config.audio_output, "alsa");
}

#[test]
fn creates_a_headless_player() {
    let _player = common::headless();
}

#[test]
fn seek_without_media_fails_with_the_command_name() {
    let player = common::headless();
    let error = player.seek_relative(10.0).unwrap_err();
    assert!(
        error.to_string().starts_with("mpv command seek: "),
        "{error}"
    );
}

#[test]
fn loads_pauses_seeks_and_stops_a_video() {
    let player = common::headless();
    player.load(common::TEST_VIDEO).unwrap();
    assert!(common::wait_for(|| player
        .seek_relative(2.0)
        .ok()
        .map(|()| true)));
    player.seek_relative(-1.0).unwrap();
    player.set_pause(true).unwrap();
    player.set_pause(false).unwrap();
    player.stop().unwrap();
}

#[test]
fn seeks_to_a_position_from_the_start() {
    let player = common::headless();
    player.load(common::TEST_VIDEO).unwrap();
    assert!(common::wait_for(|| player.seek_to(6.0).ok().map(|()| true)));
    let position = common::wait_for(|| player.time_pos().filter(|position| *position >= 5.5));
    assert!(position < 10.0, "{position}");
    player.stop().unwrap();
}

#[test]
fn loads_an_audio_only_source() {
    let player = common::headless();
    player.load(common::TEST_AUDIO).unwrap();
    assert!(common::wait_for(|| player
        .seek_relative(1.0)
        .ok()
        .map(|()| true)));
    player.stop().unwrap();
}

#[test]
fn player_is_send() {
    fn assert_send<T: Send>() {}
    assert_send::<Player>();
}
