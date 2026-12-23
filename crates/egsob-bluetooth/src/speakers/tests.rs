// SPDX-License-Identifier: GPL-3.0-only
//! Which devices are speakers.

use std::collections::HashSet;

use bluer::Uuid;

use super::{AUDIO_SINK, is_audio};

#[test]
fn an_audio_icon_a_sink_or_an_audio_class_is_a_speaker() {
    let none = HashSet::new();
    assert!(is_audio(Some("audio-card"), &none, None));
    assert!(is_audio(Some("audio-headphones"), &none, None));
    assert!(is_audio(None, &HashSet::from([AUDIO_SINK]), None));
    // A loudspeaker: major class 4 (audio and video), minor class 5.
    assert!(is_audio(None, &none, Some(0x24_0414)));
}

#[test]
fn phones_keyboards_and_unknown_devices_are_not() {
    let none = HashSet::new();
    assert!(!is_audio(Some("phone"), &none, Some(0x5a_020c)));
    assert!(!is_audio(Some("input-keyboard"), &none, Some(0x00_0540)));
    let serial = Uuid::from_u128(0x0000_1101_0000_1000_8000_0080_5f9b_34fb);
    assert!(!is_audio(None, &HashSet::from([serial]), None));
    assert!(!is_audio(None, &none, None));
}
