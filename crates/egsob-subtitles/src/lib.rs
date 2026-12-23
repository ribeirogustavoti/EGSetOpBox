// SPDX-License-Identifier: GPL-3.0-only
//! Subtitles: `OpenSubtitles` REST client and the files kept on disk (Chat Master D-40).

mod account;
mod cache;
mod opensubtitles;

use std::fmt;

pub use account::Download;
pub use cache::{MAX_SUBTITLES, SUBTITLES_DIR, SubtitleCache};
pub use opensubtitles::{
    Found, OPENSUBTITLES_API, OpenSubtitles, Query, search_answer, search_path,
};

/// A failure while asking for subtitles. It never carries an API key, a password or a token.
#[derive(Debug)]
pub enum SubtitlesError {
    /// The request failed.
    Http {
        /// What was asked, e.g. `subtitles`.
        what: String,
        /// What went wrong.
        message: String,
    },
    /// The answer is not the JSON expected.
    Json {
        /// What was asked.
        what: String,
        /// What went wrong.
        message: String,
    },
    /// A file could not be written.
    Io {
        /// The folder.
        what: String,
        /// What went wrong.
        message: String,
    },
}

impl fmt::Display for SubtitlesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Http { what, message } | Self::Io { what, message } => {
                write!(f, "{what}: {message}")
            }
            Self::Json { what, message } => write!(f, "{what}: unexpected answer: {message}"),
        }
    }
}

impl SubtitlesError {
    /// A failed request for `what`.
    pub(crate) fn http(what: &str, message: String) -> Self {
        Self::Http {
            what: what.to_owned(),
            message,
        }
    }
}

impl std::error::Error for SubtitlesError {}
