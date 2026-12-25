// SPDX-License-Identifier: GPL-3.0-only
//! Home's poster rows (Chat Master D-327, D-328, D-329, D-333, D-335): Continue watching,
//! TMDB's popular movies and series, then the catalogs of the Stremio add-ons that are on,
//! loaded on a background thread with their posters.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use egsob_catalog::{
    IMAGE_BASE, IMAGES_DIR, ImageCache, Kind, MAX_IMAGES, TMDB_API, Tmdb, TmdbTitle,
};
use egsob_data::ProgressEntry;

use crate::catalog_script::ScriptCatalogs;
use crate::library::{continue_row, in_progress};
use crate::log;
use crate::store::Store;
use crate::stremio::{catalog_rows, enabled_addons};

/// The secret that holds the TMDB API key (D-277).
pub const TMDB_KEY: &str = "tmdb.api_key";

/// A movie or a series.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaKind {
    /// A movie.
    Movie,
    /// A series.
    Series,
}

/// A title of a Stremio add-on's catalog (D-345).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StremioTitle {
    /// The add-on's manifest URL.
    pub addon: String,
    /// The title's id in the add-on, e.g. `tt1254207`.
    pub id: String,
}

/// A title on a row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Poster {
    /// Movie or series.
    pub kind: MediaKind,
    /// TMDB's id; 0 for a title of a Stremio add-on.
    pub tmdb_id: u64,
    /// The Stremio add-on it comes from, and its id there; `None` for a TMDB title.
    pub stremio: Option<StremioTitle>,
    /// The title.
    pub title: String,
    /// The poster's URL.
    pub poster_url: Option<String>,
    /// The poster's file, once downloaded.
    pub image: Option<PathBuf>,
}

/// A row of Home: its title and its posters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HomeRow {
    /// The row's title, e.g. `Popular movies`.
    pub title: String,
    /// The titles, in TMDB's order.
    pub posters: Vec<Poster>,
}

/// What Home's rows are now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HomeRows {
    /// No TMDB API key is stored (or there is no database): the Stremio catalogs' rows only.
    NoKey(Vec<HomeRow>),
    /// The rows that could be loaded; a row that failed is left out.
    Rows(Vec<HomeRow>),
}

/// Home's rows, loaded on their own thread.
pub struct HomeFeed {
    receiver: Receiver<HomeRows>,
}

impl HomeFeed {
    /// Starts loading the rows from TMDB with the key in `store` and from the Stremio
    /// add-ons stored there that are on, and their posters into `/var/lib/egsob/images`.
    #[must_use]
    pub fn start(store: Option<&Store>) -> Self {
        Self::start_with(store, ScriptCatalogs::default())
    }

    /// Starts loading the rows as [`HomeFeed::start`] does, with the rows of `scripts`'
    /// catalogs (Chat Master D-470) after the Stremio add-ons' ones.
    #[must_use]
    pub fn start_with(store: Option<&Store>, scripts: ScriptCatalogs) -> Self {
        Self::start_from(
            (TMDB_API, IMAGE_BASE),
            Path::new(IMAGES_DIR),
            store,
            scripts,
        )
    }

    /// Starts loading the rows from the TMDB API and image host in `tmdb`, and their posters
    /// into `images`.
    #[must_use]
    pub fn start_from(
        tmdb: (&str, &str),
        images: &Path,
        store: Option<&Store>,
        scripts: ScriptCatalogs,
    ) -> Self {
        let (sender, receiver) = mpsc::channel();
        let key = store.and_then(|store| match store.secret(TMDB_KEY) {
            Ok(key) => key,
            Err(error) => {
                log::warn(&format!("home: {error}"));
                None
            }
        });
        let addons = store.map_or_default(enabled_addons);
        let entries = store.map_or_default(in_progress);
        let tmdb = key.map(|key| Tmdb::with_base(tmdb.0, &key).with_images(tmdb.1));
        if tmdb.is_none() && addons.is_empty() && scripts.is_empty() {
            sender.send(HomeRows::NoKey(Vec::new())).ok();
        } else {
            let cache = ImageCache::new(images, MAX_IMAGES);
            let sources = (tmdb, addons, entries, scripts);
            thread::spawn(move || load(&sources, &cache, &sender));
        }
        Self { receiver }
    }

    /// The rows sent since the last call, the latest one; `None` when nothing new came.
    #[must_use]
    pub fn take(&self) -> Option<HomeRows> {
        self.receiver.try_iter().last()
    }
}

/// TMDB, when a key is stored; the Stremio add-ons that are on; the titles in progress; the
/// add-ons with catalogs.
type Sources = (
    Option<Tmdb>,
    Vec<(String, String)>,
    Vec<ProgressEntry>,
    ScriptCatalogs,
);

/// Loads Continue watching (D-335), the popular movies and series with TMDB, then the
/// catalogs of the add-ons, sends them, then sends them again once their posters are on
/// disk.
fn load((tmdb, addons, entries, scripts): &Sources, cache: &ImageCache, sender: &Sender<HomeRows>) {
    let tmdb = tmdb.as_ref();
    let mut rows: Vec<HomeRow> = continue_row(entries, tmdb.is_some(), addons)
        .into_iter()
        .collect();
    rows.extend(tmdb.map_or_default(popular_rows));
    rows.extend(catalog_rows(addons));
    rows.extend(scripts.rows());
    let send = |rows| match tmdb {
        Some(_) => HomeRows::Rows(rows),
        None => HomeRows::NoKey(rows),
    };
    if sender.send(send(rows.clone())).is_err() {
        return;
    }
    for poster in rows.iter_mut().flat_map(|row| row.posters.iter_mut()) {
        poster.image = fetch_image(cache, poster.poster_url.as_deref());
    }
    sender.send(send(rows)).ok();
}

/// The popular movies and series; a list that fails is left out.
fn popular_rows(tmdb: &Tmdb) -> Vec<HomeRow> {
    [
        ("Popular movies", Kind::Movie),
        ("Popular series", Kind::Series),
    ]
    .into_iter()
    .filter_map(|(title, kind)| match tmdb.popular(kind, 1) {
        Ok(page) => Some((title, page.titles)),
        Err(error) => {
            log::warn(&format!("home: {error}"));
            None
        }
    })
    .map(|(title, titles)| HomeRow {
        title: title.to_owned(),
        posters: titles.iter().map(poster).collect(),
    })
    .collect()
}

/// The file of the image at `url` from `cache`; `None` without a URL or when it cannot be
/// downloaded (a warning in the journal).
pub(crate) fn fetch_image(cache: &ImageCache, url: Option<&str>) -> Option<PathBuf> {
    url.and_then(|url| match cache.fetch(url) {
        Ok(path) => Some(path),
        Err(error) => {
            log::warn(&format!("home: image {error}"));
            None
        }
    })
}

/// A TMDB title as a poster without its file yet.
pub(crate) fn poster(title: &TmdbTitle) -> Poster {
    Poster {
        kind: match title.kind {
            Kind::Movie => MediaKind::Movie,
            Kind::Series => MediaKind::Series,
        },
        tmdb_id: title.id,
        stremio: None,
        title: title.name.clone(),
        poster_url: title.poster_url.clone(),
        image: None,
    }
}
