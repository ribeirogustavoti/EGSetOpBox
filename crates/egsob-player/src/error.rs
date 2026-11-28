// SPDX-License-Identifier: GPL-3.0-only
//! Errors returned by the player.

use std::fmt;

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
            Self::Playback(source) => write!(f, "mpv playback: {source}"),
        }
    }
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
