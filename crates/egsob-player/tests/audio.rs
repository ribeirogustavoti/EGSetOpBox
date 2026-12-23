// SPDX-License-Identifier: GPL-3.0-only
//! The audio devices and the one played on, against real libmpv (headless).

mod common;

#[test]
fn mpv_lists_its_own_choice_and_takes_a_device() {
    let player = common::headless();
    let devices = player.audio_devices().unwrap();
    let auto = devices.iter().find(|device| device.name == "auto");
    assert!(auto.is_some(), "{devices:?}");
    player.set_audio_device("auto").unwrap();
    player.set_audio_device("null/").unwrap();
    for item in [common::TEST_AUDIO, common::TEST_VIDEO] {
        player.load(item).unwrap();
        let _duration = common::wait_for(|| player.duration());
    }
}
