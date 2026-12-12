// SPDX-License-Identifier: GPL-3.0-only
//! Errors returned by the data crate.

use std::fmt;
use std::io;
use std::path::PathBuf;

/// A failure while opening or using the database, the key file or the secrets.
#[derive(Debug)]
pub enum DataError {
    /// The database file could not be opened.
    Open {
        /// The database file.
        path: PathBuf,
        /// The underlying error.
        source: rusqlite::Error,
    },
    /// An SQL statement failed.
    Sql {
        /// What was being done, e.g. `apply migration 1`.
        action: String,
        /// The underlying error.
        source: rusqlite::Error,
    },
    /// A file operation failed.
    Io {
        /// What was being done, e.g. `create the key file`.
        action: String,
        /// The file.
        path: PathBuf,
        /// The underlying error.
        source: io::Error,
    },
    /// The key file does not hold a key of the right size; it is left as it is.
    BadKey {
        /// The key file.
        path: PathBuf,
        /// Its size in bytes.
        len: u64,
    },
    /// Encrypting a secret failed.
    Crypto {
        /// What was being done, e.g. `encrypt tmdb.api_key`.
        action: String,
    },
    /// The database was written by a newer egsob: its schema is past the newest one known.
    TooNew {
        /// The database's schema version.
        found: u32,
        /// The newest schema version this egsob knows.
        known: u32,
    },
}

impl DataError {
    /// The SQL work described by `action` failed.
    pub(crate) fn sql(action: impl Into<String>, source: rusqlite::Error) -> Self {
        Self::Sql {
            action: action.into(),
            source,
        }
    }
}

impl fmt::Display for DataError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Open { path, source } => write!(f, "cannot open {}: {source}", path.display()),
            Self::Sql { action, source } => write!(f, "cannot {action}: {source}"),
            Self::Io {
                action,
                path,
                source,
            } => write!(f, "cannot {action} {}: {source}", path.display()),
            Self::BadKey { path, len } => {
                write!(f, "{} holds {len} bytes, not a 32-byte key", path.display())
            }
            Self::Crypto { action } => write!(f, "cannot {action}"),
            Self::TooNew { found, known } => write!(
                f,
                "the database has schema {found}, newer than this egsob's {known}"
            ),
        }
    }
}

impl std::error::Error for DataError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Open { source, .. } | Self::Sql { source, .. } => Some(source),
            Self::Io { source, .. } => Some(source),
            Self::BadKey { .. } | Self::Crypto { .. } | Self::TooNew { .. } => None,
        }
    }
}
