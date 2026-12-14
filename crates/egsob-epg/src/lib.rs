// SPDX-License-Identifier: GPL-3.0-only
//! EPG: guide data import and storage (Chat Master D-311).

mod xmltv;

use std::fmt;

pub use xmltv::{Programme, parse_guide, parse_time};

/// A failure while reading the guide.
#[derive(Debug)]
pub enum EpgError {
    /// The guide is not well-formed XML.
    Xml(String),
}

impl fmt::Display for EpgError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Xml(message) => write!(f, "guide XML: {message}"),
        }
    }
}

impl std::error::Error for EpgError {}
