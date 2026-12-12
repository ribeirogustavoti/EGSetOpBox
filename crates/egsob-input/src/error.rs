// SPDX-License-Identifier: GPL-3.0-only
//! Errors returned by the input crate.

use std::fmt;
use std::io;
use std::path::PathBuf;

/// A failure while opening or using the CEC adapter.
#[derive(Debug)]
pub enum InputError {
    /// The adapter could not be opened.
    Open {
        /// The adapter's device file.
        path: PathBuf,
        /// The underlying error.
        source: io::Error,
    },
    /// A CEC request to the adapter failed.
    Cec {
        /// What was being done, e.g. `claim a playback address`.
        action: &'static str,
        /// The underlying error.
        source: io::Error,
    },
}

impl InputError {
    /// `path` could not be opened.
    pub(crate) fn open(path: impl Into<PathBuf>, source: io::Error) -> Self {
        Self::Open {
            path: path.into(),
            source,
        }
    }

    /// The CEC request described by `action` failed.
    pub(crate) fn cec(action: &'static str, source: io::Error) -> Self {
        Self::Cec { action, source }
    }
}

impl fmt::Display for InputError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Open { path, source } => write!(f, "cannot open {}: {source}", path.display()),
            Self::Cec { action, source } => write!(f, "cannot {action}: {source}"),
        }
    }
}

impl std::error::Error for InputError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Open { source, .. } | Self::Cec { source, .. } => Some(source),
        }
    }
}
