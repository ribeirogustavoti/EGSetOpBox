// SPDX-License-Identifier: GPL-3.0-only
//! Where the sound plays (M8): on the connected Bluetooth speaker through `PipeWire`, or
//! else on the TV through ALSA as before (D-67).

use egsob_player::AudioDevice;

use super::Playback;
use crate::error::CoreError;
use crate::log;
use crate::speakers::Speaker;

/// mpv's own choice: its first output, ALSA, on the TV.
const TV: &str = "auto";

impl Playback {
    /// Plays the sound on the first connected speaker of `speakers` if mpv finds it, else
    /// on the TV; writes `audio output: <speaker>` or `audio output: TV`. False when a
    /// speaker is connected but mpv does not find it yet, so the TV plays.
    ///
    /// # Errors
    ///
    /// When libmpv cannot list the devices or rejects the one chosen.
    pub fn play_on(self, speakers: &[Speaker]) -> Result<bool, CoreError> {
        let devices = self.player.audio_devices().map_err(CoreError::service)?;
        let (device, name) = device(&devices, speakers);
        (self.player.set_audio_device(&device)).map_err(CoreError::service)?;
        log::info(&format!("audio output: {name}"));
        Ok(device != TV || !speakers.iter().any(|speaker| speaker.connected))
    }
}

/// The device for the first connected speaker that mpv lists (`PipeWire` names it
/// `pipewire/bluez_output.AA_BB_CC_DD_EE_FF.1`, in capitals, while `BlueZ` gives the address
/// in small letters) and the speaker's name; the TV otherwise.
fn device(devices: &[AudioDevice], speakers: &[Speaker]) -> (String, String) {
    (speakers.iter().filter(|speaker| speaker.connected))
        .find_map(|speaker| {
            let address = speaker.address.replace(':', "_").to_ascii_uppercase();
            let node = format!("bluez_output.{address}");
            (devices.iter())
                .find(|device| device.name.starts_with("pipewire/") && device.name.contains(&node))
                .map(|device| (device.name.clone(), speaker.name.clone()))
        })
        .unwrap_or_else(|| (TV.to_owned(), "TV".to_owned()))
}

#[cfg(test)]
mod tests;
