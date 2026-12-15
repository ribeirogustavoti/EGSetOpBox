// SPDX-License-Identifier: GPL-3.0-only
//! Errors returned by the player.

use std::fmt;

use libmpv2::mpv_error;

/// An error from libmpv, with the step that failed.
#[derive(Debug)]
pub enum PlayerError {
    /// libmpv could not be created, or rejected an initial option.
    Init(libmpv2::Error),
    /// A property could not be set or read.
    Property {
        /// mpv property name.
        name: String,
        /// Error reported by libmpv.
        source: libmpv2::Error,
    },
    /// libmpv rejected a command.
    Command {
        /// mpv command name.
        name: String,
        /// Error reported by libmpv.
        source: libmpv2::Error,
    },
    /// libmpv could not create its OpenGL render context or draw a frame.
    Render(libmpv2::Error),
    /// The current item could not be opened or played.
    Playback(libmpv2::Error),
}

impl fmt::Display for PlayerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Init(source) => write!(f, "cannot initialise libmpv: {source}"),
            Self::Property { name, source } => write!(f, "mpv property {name}: {source}"),
            Self::Command { name, source } => write!(f, "mpv command {name}: {source}"),
            Self::Render(source) => write!(f, "mpv render: {source}"),
            Self::Playback(source) => write_playback(f, source),
        }
    }
}

/// Writes why an item did not play, in words for the TV and with mpv's code for the journal
/// (Chat Master D-349), e.g. `the video could not be opened (mpv error -13)`.
fn write_playback(f: &mut fmt::Formatter<'_>, source: &libmpv2::Error) -> fmt::Result {
    let libmpv2::Error::Raw(code) = source else {
        return write!(f, "mpv playback: {source}");
    };
    let reason = match *code {
        mpv_error::LoadingFailed => "the video could not be opened",
        mpv_error::AoInitFailed => "the sound output could not start",
        mpv_error::VoInitFailed => "the picture output could not start",
        mpv_error::NothingToPlay => "there is no picture or sound to play",
        mpv_error::UnknownFormat => "the video format is not recognised",
        _ => "the video could not be played",
    };
    write!(f, "{reason} (mpv error {code})")
}

impl std::error::Error for PlayerError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Init(source)
            | Self::Property { source, .. }
            | Self::Command { source, .. }
            | Self::Render(source)
            | Self::Playback(source) => Some(source),
        }
    }
}
