// SPDX-License-Identifier: GPL-3.0-only
//! Where the sound goes: the audio devices mpv finds, and the one it plays on (mpv
//! `audio-device-list` and `audio-device`). A device names its output too, e.g.
//! `alsa/default` or `pipewire/bluez_output.AA_BB_CC_DD_EE_FF.1`, so choosing one also
//! changes the output.

use libmpv2::Mpv;

use crate::error::PlayerError;
use crate::tracks::property;

/// An audio device mpv found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioDevice {
    /// Its name, e.g. `alsa/default`; `auto` is mpv's own choice.
    pub name: String,
    /// What it is, e.g. `JBL Flip 5`.
    pub description: String,
}

/// The audio devices mpv finds now.
pub(crate) fn devices(mpv: &Mpv) -> Result<Vec<AudioDevice>, PlayerError> {
    let count: i64 = property(mpv, "audio-device-list/count")?;
    (0..count)
        .map(|n| {
            let prefix = format!("audio-device-list/{n}");
            Ok(AudioDevice {
                name: property(mpv, &format!("{prefix}/name"))?,
                description: property(mpv, &format!("{prefix}/description"))?,
            })
        })
        .collect()
}

/// Plays the sound on device `name` (one of [`devices`]) from now on.
pub(crate) fn set_device(mpv: &Mpv, name: &str) -> Result<(), PlayerError> {
    (mpv.set_property("audio-device", name)).map_err(|source| PlayerError::Property {
        name: "audio-device".to_owned(),
        source,
    })
}
