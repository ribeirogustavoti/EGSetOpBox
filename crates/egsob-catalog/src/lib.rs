// SPDX-License-Identifier: GPL-3.0-only
//! Catalog: TMDB, Stremio bridge, the Stremio account and search (Chat Master D-328, D-329,
//! D-478, D-480).

mod addon_catalog;
mod details;
mod images;
mod stremio;
mod stremio_account;
mod stremio_json;
mod tmdb;

use std::fmt;

pub use addon_catalog::{COMMUNITY_ADDONS, CommunityAddon, CommunityList, community_addons};
pub use details::{Details, Episode, Season};
pub use images::{IMAGES_DIR, ImageCache, MAX_IMAGES};
pub use stremio::{
    Meta, MetaPreview, StreamTarget, Stremio, StremioCatalog, StremioManifest, StremioResource,
    StremioStream, StremioSubtitle, TorrentTarget, Video,
};
pub use stremio_account::{AccountAddon, AccountAnswer, AuthKey, STREMIO_API, StremioAccount};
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
    /// A file could not be written or read.
    Io {
        /// The file or folder.
        what: String,
        /// What went wrong.
        message: String,
    },
}

impl fmt::Display for CatalogError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Http { what, message } | Self::Io { what, message } => {
                write!(f, "{what}: {message}")
            }
            Self::Json { what, message } => write!(f, "{what}: unexpected answer: {message}"),
        }
    }
}

impl std::error::Error for CatalogError {}
