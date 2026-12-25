// SPDX-License-Identifier: GPL-3.0-only
//! The device chosen for the speakers.

use egsob_player::AudioDevice;

use super::device;
use crate::speakers::Speaker;

fn audio(name: &str) -> AudioDevice {
    AudioDevice {
        name: name.to_owned(),
        description: String::new(),
    }
}

fn speaker(address: &str, connected: bool) -> Speaker {
    Speaker {
        address: address.to_owned(),
        name: format!("Speaker {address}"),
        paired: true,
        connected,
    }
}

const FLIP: &str = "pipewire/bluez_output.AA_BB_CC_DD_EE_FF.1";

#[test]
fn a_connected_speaker_mpv_lists_gets_the_sound() {
    let devices = [audio("auto"), audio("alsa/default"), audio(FLIP)];
    let speakers = [
        speaker("11:22:33:44:55:66", true),
        speaker("AA:BB:CC:DD:EE:FF", true),
    ];
    let (name, speaker) = device(&devices, &speakers);
    assert_eq!(name, FLIP);
    assert_eq!(speaker, "Speaker AA:BB:CC:DD:EE:FF");
}

#[test]
fn otherwise_the_tv_does() {
    let devices = [audio("auto"), audio(FLIP)];
    let off = [speaker("AA:BB:CC:DD:EE:FF", false)];
    assert_eq!(device(&devices, &off), ("auto".to_owned(), "TV".to_owned()));
    let unlisted = [speaker("AA:BB:CC:DD:EE:FF", true)];
    assert_eq!(device(&[audio("auto")], &unlisted).1, "TV");
    assert_eq!(device(&devices, &[]).0, "auto");
}

#[test]
fn a_speaker_in_small_letters_gets_its_device() {
    let stockwell = "pipewire/bluez_output.04_21_44_60_9F_87.1";
    let devices = [audio("auto"), audio(stockwell)];
    let speakers = [speaker("04:21:44:60:9f:87", true)];
    let (name, speaker) = device(&devices, &speakers);
    assert_eq!(name, stockwell);
    assert_eq!(speaker, "Speaker 04:21:44:60:9f:87");
}
