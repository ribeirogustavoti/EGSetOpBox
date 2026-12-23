// SPDX-License-Identifier: GPL-3.0-only
//! The CEC key map (Chat Master D-248, D-308, D-311, D-437) and the actions' names (D-436).

use egsob_core::Action;

#[test]
fn arrows_select_and_exit() {
    assert_eq!(Action::from_cec_key(0x00), Some(Action::Ok));
    assert_eq!(Action::from_cec_key(0x01), Some(Action::Up));
    assert_eq!(Action::from_cec_key(0x02), Some(Action::Down));
    assert_eq!(Action::from_cec_key(0x03), Some(Action::Left));
    assert_eq!(Action::from_cec_key(0x04), Some(Action::Right));
    assert_eq!(Action::from_cec_key(0x0d), Some(Action::Back));
}

#[test]
fn playback_keys() {
    assert_eq!(Action::from_cec_key(0x44), Some(Action::Play));
    assert_eq!(Action::from_cec_key(0x45), Some(Action::Stop));
    assert_eq!(Action::from_cec_key(0x46), Some(Action::Pause));
    assert_eq!(Action::from_cec_key(0x48), Some(Action::Rewind));
    assert_eq!(Action::from_cec_key(0x49), Some(Action::FastForward));
}

#[test]
fn channels_and_numbers() {
    assert_eq!(Action::from_cec_key(0x30), Some(Action::ChannelUp));
    assert_eq!(Action::from_cec_key(0x31), Some(Action::ChannelDown));
    assert_eq!(Action::from_cec_key(0x20), Some(Action::Digit(0)));
    assert_eq!(Action::from_cec_key(0x29), Some(Action::Digit(9)));
}

#[test]
fn the_yellow_key_marks_a_favourite() {
    assert_eq!(Action::from_cec_key(0x74), Some(Action::Favourite));
    for code in [0x71, 0x72, 0x73] {
        assert_eq!(Action::from_cec_key(code), None, "code {code:#04x}");
    }
}

#[test]
fn the_guide_key_opens_the_guide() {
    assert_eq!(Action::from_cec_key(0x53), Some(Action::Guide));
}

#[test]
fn other_keys_are_not_used() {
    for code in [
        0x05, 0x09, 0x0a, 0x2a, 0x2b, 0x40, 0x41, 0x42, 0x43, 0x47, 0x61, 0xff,
    ] {
        assert_eq!(Action::from_cec_key(code), None, "code {code:#04x}");
    }
}

#[test]
fn names_are_lowercase_words() {
    assert_eq!(Action::Ok.name(), "ok");
    assert_eq!(Action::ChannelUp.name(), "channel up");
    assert_eq!(Action::PlayPause.name(), "play pause");
    assert_eq!(Action::FastForward.name(), "fast forward");
    assert_eq!(Action::Digit(4).name(), "digit 4");
    assert_eq!(Action::Guide.name(), "guide");
}

#[test]
fn live_keys() {
    assert_eq!(Action::from_cec_key(0x32), Some(Action::PreviousChannel));
    assert_eq!(Action::from_cec_key(0x35), Some(Action::Info));
    assert_eq!(Action::PreviousChannel.name(), "previous channel");
}

#[test]
fn options_has_a_name_but_no_remote_code_yet() {
    assert_eq!(Action::Options.name(), "options");
    assert!((0..=u8::MAX).all(|code| Action::from_cec_key(code) != Some(Action::Options)));
}

#[test]
fn the_subtitles_and_audio_keys_open_their_options() {
    assert_eq!(Action::from_cec_key(0x51), Some(Action::Subtitles));
    assert_eq!(Action::from_cec_key(0x33), Some(Action::Audio));
    assert_eq!(Action::Subtitles.name(), "subtitles");
    assert_eq!(Action::Audio.name(), "audio");
}
