// SPDX-License-Identifier: GPL-3.0-only
//! The libmpv player handle.

use libmpv2::Mpv;

use crate::audio::{self, AudioDevice};
use crate::error::PlayerError;
use crate::tracks::{self, Track, TrackKind};

/// Space kept free around the video, each side a share of the window, from 0 to 1.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Margins {
    pub left: f64,
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
}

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

/// mpv options that write mpv's own messages to stderr (the journal) without reading the
/// terminal or printing the status line (Chat Master D-203).
const MESSAGE_OPTIONS: [(&str, &str); 5] = [
    ("terminal", "yes"),
    ("input-terminal", "no"),
    ("quiet", "yes"),
    ("msg-color", "no"),
    ("msg-module", "yes"),
];

/// mpv's `msg-level` for the box's `level` (Chat Master D-426): `debug` is mpv's `v`, and below
/// it the demuxer writes errors only, since its warnings about live streams hold whole
/// addresses, which stay out of the journal (D-399, D-411), and a file's tags are not written,
/// since they can hold addresses too (D-459). Any other level is mpv's own.
fn message_level(level: &str) -> String {
    match level {
        "warn" | "info" => format!("all={level},ffmpeg/demuxer=error,display-tags=no"),
        "debug" => "all=v".to_owned(),
        level => format!("all={level}"),
    }
}

/// Output drivers and message level for a new player (mpv `vo`, `ao` and `msg-level`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerConfig {
    /// mpv `vo` value, e.g. `libmpv` or `null`.
    pub video_output: String,
    /// mpv `ao` value, e.g. `alsa` or `null`.
    pub audio_output: String,
    /// Lowest level of mpv's messages written to stderr: the box's `error`, `warn`, `info` or
    /// `debug` (D-426), or another of mpv's levels: `no`, `fatal`, `status`, `v` or `trace`.
    pub log_level: String,
}

impl PlayerConfig {
    /// Outputs for the TV: video drawn by the UI (`vo=libmpv`), audio to ALSA (`ao=alsa`),
    /// and mpv's warnings and errors on stderr (`warn`).
    #[must_use]
    pub fn tv() -> Self {
        Self {
            video_output: "libmpv".to_owned(),
            audio_output: "alsa".to_owned(),
            log_level: "warn".to_owned(),
        }
    }
}

/// A libmpv player that always decodes in software (`hwdec=no`), renders with mpv's `fast`
/// profile and draws frames without waiting for their display time (Chat Master D-158, D-228,
/// D-241).
pub struct Player {
    mpv: Mpv,
}

impl Player {
    /// Creates a player with the outputs and message level of `config`.
    ///
    /// # Errors
    ///
    /// [`PlayerError::Init`] when libmpv cannot be created or rejects an option, e.g. an
    /// unknown `log_level`.
    pub fn new(config: &PlayerConfig) -> Result<Self, PlayerError> {
        let msg_level = message_level(&config.log_level);
        let mpv = Mpv::with_initializer(|init| {
            // First, so that the options below override the profile's values
            init.set_option("profile", "fast")?;
            // Drawing a frame must not wait on the UI thread for its display time
            init.set_option("video-timing-offset", "0")?;
            init.set_option("vo", config.video_output.as_str())?;
            init.set_option("ao", config.audio_output.as_str())?;
            init.set_option("hwdec", "no")?;
            for script in LUA_SCRIPT_OPTIONS {
                init.set_option(script, "no")?;
            }
            for (name, value) in MESSAGE_OPTIONS {
                init.set_option(name, value)?;
            }
            init.set_option("msg-level", msg_level.as_str())?;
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
        self.load_with_audio(url, None)
    }

    /// Starts playing `url` with the separate audio stream `audio`, if given, as an external
    /// audio track, replacing the current item. A previous item's audio is never kept
    /// (Chat Master D-232).
    ///
    /// # Errors
    ///
    /// [`PlayerError::Command`] when libmpv rejects a command.
    pub fn load_with_audio(&self, url: &str, audio: Option<&str>) -> Result<(), PlayerError> {
        self.set_audio_files(audio)?;
        self.command("loadfile", &[url])
    }

    /// Makes `audio`, if given, the only external audio track of the next item.
    pub(crate) fn set_audio_files(&self, audio: Option<&str>) -> Result<(), PlayerError> {
        self.command("change-list", &["audio-files", "clr", ""])?;
        if let Some(audio) = audio {
            self.command("change-list", &["audio-files", "append", audio])?;
        }
        Ok(())
    }

    /// Writes mpv's messages from `level` on, at once, as [`PlayerConfig::log_level`] does
    /// at the start (Chat Master D-426).
    ///
    /// # Errors
    ///
    /// [`PlayerError::Property`] when libmpv rejects the level.
    pub fn set_log_level(&self, level: &str) -> Result<(), PlayerError> {
        self.mpv
            .set_property("msg-level", message_level(level))
            .map_err(|source| PlayerError::Property {
                name: "msg-level".to_owned(),
                source,
            })
    }

    /// Draws the video inside `margins`, each a share of the window (Chat Master D-438): the
    /// picture in a corner while the guide shows; [`Margins::default`] fills the window again.
    ///
    /// # Errors
    ///
    /// [`PlayerError::Property`] when libmpv rejects a margin: each is from 0 to 1.
    pub fn set_margins(&self, margins: Margins) -> Result<(), PlayerError> {
        let Margins {
            left,
            top,
            right,
            bottom,
        } = margins;
        for (side, share) in [
            ("left", left),
            ("top", top),
            ("right", right),
            ("bottom", bottom),
        ] {
            let name = format!("video-margin-ratio-{side}");
            (self.mpv.set_property(&name, share))
                .map_err(|source| PlayerError::Property { name, source })?;
        }
        Ok(())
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

    /// Seeks to `seconds` from the start, to the nearest keyframe (a title resumed, Chat
    /// Master D-335).
    ///
    /// # Errors
    ///
    /// [`PlayerError::Command`] when nothing is playing or libmpv rejects the seek.
    pub fn seek_to(&self, seconds: f64) -> Result<(), PlayerError> {
        let position = seconds.to_string();
        self.command("seek", &[position.as_str(), "absolute"])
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

    /// Whether the current item is a live stream: mpv has loaded it and cannot seek in it
    /// (Chat Master D-239). `false` while nothing is loaded or mpv does not know yet.
    #[must_use]
    pub fn is_live(&self) -> bool {
        self.mpv.get_property::<bool>("seekable") == Ok(false)
    }

    /// How full the buffer is, 0 to 100 %, while playback waits for data (mpv's
    /// `paused-for-cache` and `cache-buffering-state`); `None` while it plays or nothing is
    /// loaded (Chat Master D-422).
    #[must_use]
    pub fn buffering(&self) -> Option<u8> {
        if self.mpv.get_property::<bool>("paused-for-cache") != Ok(true) {
            return None;
        }
        let percent: i64 = self.mpv.get_property("cache-buffering-state").unwrap_or(0);
        u8::try_from(percent.clamp(0, 100)).ok()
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

    /// The audio devices mpv finds now.
    ///
    /// # Errors
    ///
    /// [`PlayerError::Property`] when libmpv cannot list them.
    pub fn audio_devices(&self) -> Result<Vec<AudioDevice>, PlayerError> {
        audio::devices(&self.mpv)
    }

    /// Plays the sound on device `name`, one of [`Player::audio_devices`], from now on.
    ///
    /// # Errors
    ///
    /// [`PlayerError::Property`] when libmpv rejects it.
    pub fn set_audio_device(&self, name: &str) -> Result<(), PlayerError> {
        audio::set_device(&self.mpv, name)
    }

    /// Plays track `id` of `kind` (an id of [`Player::tracks`]), or no track of that kind with
    /// `None`: subtitles off.
    ///
    /// # Errors
    ///
    /// [`PlayerError::Property`] when libmpv rejects the track.
    pub fn select_track(&self, kind: TrackKind, id: Option<i64>) -> Result<(), PlayerError> {
        tracks::select(&self.mpv, kind, id)
    }

    /// Adds the subtitle file at `path` to the current item as a track named `title` in
    /// `language` (e.g. `por`), and shows it.
    ///
    /// # Errors
    ///
    /// [`PlayerError::Command`] when libmpv rejects the file.
    pub fn add_subtitle(&self, path: &str, title: &str, language: &str) -> Result<(), PlayerError> {
        self.command("sub-add", &[path, "select", title, language])
    }

    /// Draws subtitles `size` scaled pixels high (mpv `sub-font-size`, measured on a window
    /// 720 pixels high).
    ///
    /// # Errors
    ///
    /// [`PlayerError::Property`] when libmpv rejects the size.
    pub fn set_subtitle_size(&self, size: u32) -> Result<(), PlayerError> {
        self.mpv
            .set_property("sub-font-size", i64::from(size))
            .map_err(|source| PlayerError::Property {
                name: "sub-font-size".to_owned(),
                source,
            })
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

    pub(crate) fn command(&self, name: &str, args: &[&str]) -> Result<(), PlayerError> {
        self.mpv
            .command(name, args)
            .map_err(|source| PlayerError::Command {
                name: name.to_owned(),
                source,
            })
    }
}
