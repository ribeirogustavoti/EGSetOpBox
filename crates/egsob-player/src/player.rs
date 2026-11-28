// SPDX-License-Identifier: GPL-3.0-only
//! The libmpv player handle.

use libmpv2::Mpv;

use crate::error::PlayerError;
use crate::tracks::{self, Track};

/// mpv options that load mpv's built-in Lua scripts. All are off: Lua 5.4, loaded by libinput,
/// exports the same symbols as mpv's Lua 5.1 and crashes its script threads.
const LUA_SCRIPT_OPTIONS: [&str; 11] = [
    "load-scripts",
    "ytdl",
    "osc",
    "load-stats-overlay",
    "load-console",
    "load-osd-console",
    "load-auto-profiles",
    "load-select",
    "load-commands",
    "load-positioning",
    "load-context-menu",
];

/// Output drivers for a new player (mpv `vo` and `ao`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerConfig {
    /// mpv `vo` value, e.g. `libmpv` or `null`.
    pub video_output: String,
    /// mpv `ao` value, e.g. `alsa` or `null`.
    pub audio_output: String,
}

impl PlayerConfig {
    /// Outputs for the TV: video drawn by the UI (`vo=libmpv`), audio to ALSA (`ao=alsa`).
    #[must_use]
    pub fn tv() -> Self {
        Self {
            video_output: "libmpv".to_owned(),
            audio_output: "alsa".to_owned(),
        }
    }
}

/// A libmpv player that always decodes in software (`hwdec=no`).
pub struct Player {
    mpv: Mpv,
}

impl Player {
    /// Creates a player with the outputs of `config`.
    ///
    /// # Errors
    ///
    /// [`PlayerError::Init`] when libmpv cannot be created or rejects an option.
    pub fn new(config: &PlayerConfig) -> Result<Self, PlayerError> {
        let mpv = Mpv::with_initializer(|init| {
            init.set_option("vo", config.video_output.as_str())?;
            init.set_option("ao", config.audio_output.as_str())?;
            init.set_option("hwdec", "no")?;
            for script in LUA_SCRIPT_OPTIONS {
                init.set_option(script, "no")?;
            }
            Ok(())
        })
        .map_err(PlayerError::Init)?;
        Ok(Self { mpv })
    }

    /// Starts playing `url` (a file path, or an HTTP or HLS URL), replacing the current item.
    ///
    /// # Errors
    ///
    /// [`PlayerError::Command`] when libmpv rejects the command.
    pub fn load(&self, url: &str) -> Result<(), PlayerError> {
        self.command("loadfile", &[url])
    }

    /// Pauses (`true`) or resumes (`false`) playback.
    ///
    /// # Errors
    ///
    /// [`PlayerError::Property`] when libmpv rejects the change.
    pub fn set_pause(&self, paused: bool) -> Result<(), PlayerError> {
        self.mpv
            .set_property("pause", paused)
            .map_err(|source| PlayerError::Property {
                name: "pause".to_owned(),
                source,
            })
    }

    /// Seeks by `seconds` from the current position (negative = back), to the nearest keyframe.
    ///
    /// # Errors
    ///
    /// [`PlayerError::Command`] when nothing is playing or libmpv rejects the seek.
    pub fn seek_relative(&self, seconds: f64) -> Result<(), PlayerError> {
        let offset = seconds.to_string();
        self.command("seek", &[offset.as_str(), "relative"])
    }

    /// Playback position in seconds; `None` when mpv has no position (nothing loaded).
    #[must_use]
    pub fn time_pos(&self) -> Option<f64> {
        self.mpv.get_property("time-pos").ok()
    }

    /// Duration in seconds; `None` when mpv has no duration (live streams, nothing loaded).
    #[must_use]
    pub fn duration(&self) -> Option<f64> {
        self.mpv.get_property("duration").ok()
    }

    /// Whether playback is paused.
    ///
    /// # Errors
    ///
    /// [`PlayerError::Property`] when libmpv cannot read the `pause` property.
    pub fn is_paused(&self) -> Result<bool, PlayerError> {
        tracks::property(&self.mpv, "pause")
    }

    /// Audio and subtitle tracks of the current item; empty when nothing is loaded.
    ///
    /// # Errors
    ///
    /// [`PlayerError::Property`] when libmpv cannot read the track list.
    pub fn tracks(&self) -> Result<Vec<Track>, PlayerError> {
        tracks::read(&self.mpv)
    }

    /// Stops playback and clears the current item.
    ///
    /// # Errors
    ///
    /// [`PlayerError::Command`] when libmpv rejects the command.
    pub fn stop(&self) -> Result<(), PlayerError> {
        self.command("stop", &[])
    }

    /// The libmpv handle, for the crate's render module.
    pub(crate) fn mpv(&self) -> &Mpv {
        &self.mpv
    }

    fn command(&self, name: &str, args: &[&str]) -> Result<(), PlayerError> {
        self.mpv
            .command(name, args)
            .map_err(|source| PlayerError::Command {
                name: name.to_owned(),
                source,
            })
    }
}
