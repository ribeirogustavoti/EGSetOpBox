// SPDX-License-Identifier: GPL-3.0-only
//! Catalog: TMDB, Stremio bridge and search (Chat Master D-328).

mod details;
mod tmdb;

use std::fmt;

pub use details::{Details, Episode, Season};
pub use tmdb::{IMAGE_BASE, Kind, Page, TMDB_API, Tmdb, TmdbTitle};

/// A failure while asking a catalog. It never carries an API key.
#[derive(Debug)]
pub enum CatalogError {
    /// The request failed.
    Http {
        /// What was asked, e.g. `movie/popular`.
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
}

impl fmt::Display for CatalogError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Http { what, message } => write!(f, "{what}: {message}"),
            Self::Json { what, message } => write!(f, "{what}: unexpected answer: {message}"),
        }
    }
}

impl std::error::Error for CatalogError {}
