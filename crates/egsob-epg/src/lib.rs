// SPDX-License-Identifier: GPL-3.0-only
//! EPG: guide data import and storage (Chat Master D-311).

mod download;
mod xmltv;

use std::fmt;

pub use download::{download_guide, read_guide_gz};
pub use xmltv::{Programme, parse_guide, parse_time};

/// A failure while downloading or reading the guide.
#[derive(Debug)]
pub enum EpgError {
    /// The download failed.
    Http {
        /// The URL that was requested.
        url: String,
        /// What went wrong.
        message: String,
    },
    /// The guide is not well-formed XML, or not gzip when it should be.
    Xml(String),
}

impl fmt::Display for EpgError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Http { url, message } => write!(f, "HTTP {url}: {message}"),
            Self::Xml(message) => write!(f, "guide XML: {message}"),
        }
    }
}

impl std::error::Error for EpgError {}
