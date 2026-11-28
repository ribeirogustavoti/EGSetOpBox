// SPDX-License-Identifier: GPL-3.0-only
//! The error that core hands to the app (Chat Master D-181).

use std::error::Error;
use std::fmt;

/// A failure inside a core service; its message is meant for logs.
#[derive(Debug)]
pub struct CoreError {
    source: Box<dyn Error + Send + Sync + 'static>,
}

impl CoreError {
    /// Wraps a service crate's error without exposing its type.
    pub(crate) fn service(source: impl Error + Send + Sync + 'static) -> Self {
        Self {
            source: Box::new(source),
        }
    }

    /// An error that core itself detects, described by `text`.
    pub(crate) fn message(text: &str) -> Self {
        Self {
            source: text.into(),
        }
    }
}

impl fmt::Display for CoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.source.fmt(f)
    }
}

impl Error for CoreError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(self.source.as_ref())
    }
}
