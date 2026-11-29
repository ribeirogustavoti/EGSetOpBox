// SPDX-License-Identifier: GPL-3.0-only
//! Errors returned by the resolver.

use std::fmt;
use std::io;
use std::path::PathBuf;

/// A failure while fetching, checking, installing or running a tool.
#[derive(Debug)]
pub enum ResolverError {
    /// An HTTP request failed.
    Http {
        /// The URL that was requested.
        url: String,
        /// What went wrong.
        message: String,
    },
    /// A file could not be read, written or renamed.
    Io {
        /// The file or directory.
        path: PathBuf,
        /// The underlying error.
        source: io::Error,
    },
    /// The published checksums have no entry for this file.
    MissingChecksum {
        /// The file name looked for.
        name: String,
    },
    /// The downloaded file does not have the published SHA-256.
    ChecksumMismatch {
        /// The file name.
        name: String,
    },
    /// A file could not be taken out of a zip archive.
    Unzip {
        /// The archive.
        path: PathBuf,
        /// What went wrong.
        message: String,
    },
    /// A tool did not start, failed or printed something unexpected.
    Tool {
        /// The tool's command line, shortened.
        command: String,
        /// What went wrong.
        message: String,
    },
    /// A tool did not finish in time and was stopped.
    Timeout {
        /// The tool's command line, shortened.
        command: String,
    },
}

impl ResolverError {
    /// An I/O error on `path`.
    pub(crate) fn io(path: impl Into<PathBuf>, source: io::Error) -> Self {
        Self::Io {
            path: path.into(),
            source,
        }
    }
}

impl fmt::Display for ResolverError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Http { url, message } => write!(f, "HTTP {url}: {message}"),
            Self::Io { path, source } => write!(f, "{}: {source}", path.display()),
            Self::MissingChecksum { name } => write!(f, "no published SHA-256 for {name}"),
            Self::ChecksumMismatch { name } => write!(f, "SHA-256 of {name} does not match"),
            Self::Unzip { path, message } => write!(f, "unzip {}: {message}", path.display()),
            Self::Tool { command, message } => write!(f, "{command}: {message}"),
            Self::Timeout { command } => write!(f, "{command}: timed out"),
        }
    }
}

impl std::error::Error for ResolverError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}
