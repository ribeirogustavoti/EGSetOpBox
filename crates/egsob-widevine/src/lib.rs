// SPDX-License-Identifier: GPL-3.0-only
//! Widevine: protected DASH streams through Google's unmodified module (Chat Master D-350,
//! D-354). Keys stay inside the module and nothing decrypted is written to disk.

// The module has a C++ interface (D-58).
#![allow(unsafe_code)]

pub mod client;
pub mod dash;
pub mod fetch;
pub mod helper;
pub mod licence;
pub mod live;
pub mod module;
pub mod mp4;
pub mod server;
pub mod track;
pub mod wrap;

use std::{fmt, io};

/// A failure while opening or playing a protected stream.
#[derive(Debug)]
pub enum WidevineError {
    /// The DASH manifest cannot be read, or has nothing that the box plays.
    Manifest(String),
    /// Google's module cannot be loaded, or fails.
    Module(String),
    /// A request to a server failed.
    Http {
        /// The server.
        host: String,
        /// What went wrong.
        message: String,
    },
    /// A pipe, a socket or a process failed.
    Io(io::Error),
    /// The licence does not allow playing.
    Licence(String),
    /// The helper process failed.
    Helper(String),
    /// The helper process could not open the stream, for this reason.
    Refused(String),
    /// An MP4 file is not as expected.
    Mp4(String),
}

impl fmt::Display for WidevineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Manifest(message) | Self::Mp4(message) => {
                write!(f, "the channel's stream cannot be read ({message})")
            }
            Self::Module(message) => write!(f, "Google's Widevine module failed ({message})"),
            Self::Http { host, message } => {
                write!(f, "{host} did not answer as expected ({message})")
            }
            Self::Io(error) => write!(f, "{error}"),
            Self::Licence(message) => write!(f, "the channel's licence was not given ({message})"),
            Self::Helper(message) => write!(f, "the Widevine helper failed ({message})"),
            Self::Refused(message) => write!(f, "{message}"),
        }
    }
}

impl std::error::Error for WidevineError {}

impl From<io::Error> for WidevineError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}
