// SPDX-License-Identifier: GPL-3.0-only
//! Widevine: protected DASH streams through Google's unmodified module (Chat Master D-350,
//! D-354). Keys stay inside the module and nothing decrypted is written to disk.

pub mod dash;
pub mod mp4;

use std::fmt;

/// A failure while opening or playing a protected stream.
#[derive(Debug)]
pub enum WidevineError {
    /// The DASH manifest cannot be read, or has nothing that the box plays.
    Manifest(String),
    /// An MP4 file is not as expected.
    Mp4(String),
}

impl fmt::Display for WidevineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Manifest(message) => write!(f, "manifest: {message}"),
            Self::Mp4(message) => write!(f, "MP4: {message}"),
        }
    }
}

impl std::error::Error for WidevineError {}
