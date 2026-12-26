// SPDX-License-Identifier: GPL-3.0-only
//! The Stremio add-ons typed in Settings (Chat Master D-332, D-336): adding one by its
//! manifest URL on a background thread, turning it on or off, removing it, the add-on the
//! VM image adds at start (D-337), and their catalogs as Home's rows (D-333).

use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;

use egsob_catalog::{MetaPreview, Stremio};

use crate::home::{HomeRow, MediaKind, Poster, StremioTitle};
use crate::log;
use crate::store::Store;

/// The environment variable with the manifest URL of an add-on to add at start when it is
/// not stored yet; only the VM image sets it, for the smoke test (D-337).
pub const STREMIO_ADDON_ENV: &str = "EGSOB_STREMIO_ADDON";

/// A stored Stremio add-on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StremioAddon {
    /// The row's id.
    pub id: i64,
    /// The manifest's URL.
    pub url: String,
    /// The add-on's name.
    pub name: String,
    /// Whether it is on.
    pub enabled: bool,
    /// Whether it came from the Stremio account (D-483).
    pub from_account: bool,
}

/// An add-on being added: its manifest is read on its own thread.
pub struct StremioAdd {
    url: String,
    receiver: Receiver<Result<String, String>>,
}

impl StremioAdd {
    /// Starts reading the manifest at `url` (`https://…/manifest.json`, 10 s, at most
    /// 1 MiB).
    #[must_use]
    pub fn start(url: &str) -> Self {
        let (sender, receiver) = mpsc::channel();
        let url = url.trim().to_owned();
        let addon = Stremio::new(&url);
        thread::spawn(move || {
            let name = match addon {
                Some(addon) => addon
                    .manifest()
                    .map(|manifest| manifest.name)
                    .map_err(|error| error.to_string()),
                None => Err("not a manifest URL (https://…/manifest.json)".to_owned()),
            };
            // The receiver is gone when the add was abandoned; the result is not needed.
            sender.send(name).ok();
        });
        Self { url, receiver }
    }

    /// Once the manifest was read, stores the add-on in `store` and writes `stremio add-on
    /// "<name>" added`, or `warning: stremio add-on: <reason>`; `Some(true)` when it was
    /// stored, `None` while the manifest is being read.
    #[must_use]
    pub fn poll(&self, store: &Store) -> Option<bool> {
        let name = match self.receiver.try_recv() {
            Ok(name) => name,
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => Err("the add stopped without a result".to_owned()),
        };
        let stored = name.and_then(|name| {
            (store.add_stremio(&self.url, &name))
                .map(|()| name)
                .map_err(|error| error.to_string())
        });
        Some(match stored {
            Ok(name) => {
                log::info(&format!("stremio add-on \"{name}\" added"));
                true
            }
            Err(reason) => {
                log::warn(&format!("stremio add-on: {reason}"));
                false
            }
        })
    }
}

/// The add-on of [`STREMIO_ADDON_ENV`] to add at start, when it is set and not stored in
/// `store` yet; writes `stremio add-ons ready (<count>)` with the add-ons stored.
#[must_use]
pub fn stremio_at_start(store: &Store) -> Option<StremioAdd> {
    let stored = store.stremio_addons().unwrap_or_else(|error| {
        log::warn(&format!("stremio add-ons: {error}"));
        Vec::new()
    });
    log::info(&format!("stremio add-ons ready ({})", stored.len()));
    let url = std::env::var(STREMIO_ADDON_ENV).ok()?;
    let known = stored.iter().any(|addon| addon.url == url.trim());
    (!known).then(|| StremioAdd::start(&url))
}

/// Turns `addon` on or off and writes `stremio add-on "<name>" on|off`; true when it
/// changed.
pub fn set_stremio_enabled(store: &Store, addon: &StremioAddon, enabled: bool) -> bool {
    let state = if enabled { "on" } else { "off" };
    report(
        &addon.name,
        state,
        store.set_stremio_enabled(addon.id, enabled),
    )
}

/// Removes `addon` and writes `stremio add-on "<name>" removed`; true when it was removed.
pub fn remove_stremio(store: &Store, addon: &StremioAddon) -> bool {
    report(&addon.name, "removed", store.remove_stremio(addon.id))
}

/// The manifest URL and the name of each add-on in `store` that is on, in order.
pub(crate) fn enabled_addons(store: &Store) -> Vec<(String, String)> {
    let stored = store.stremio_addons().unwrap_or_else(|error| {
        log::warn(&format!("stremio add-ons: {error}"));
        Vec::new()
    });
    (stored.into_iter())
        .filter(|addon| addon.enabled)
        .map(|addon| (addon.url, addon.name))
        .collect()
}

/// A row per catalog of movies or series of `addons` that needs no extra, titled `<catalog>
/// · <add-on>`, with its first page (D-327, D-333); each writes `stremio catalog "<row>":
/// <count> titles`, or a warning when it cannot be read.
pub(crate) fn catalog_rows(addons: &[(String, String)]) -> Vec<HomeRow> {
    rows(addons, None)
}

/// A row per catalog of movies or series of `addons` that can be searched, with the titles
/// found for `text` (D-331), as for [`catalog_rows`].
pub(crate) fn search_rows(addons: &[(String, String)], text: &str) -> Vec<HomeRow> {
    rows(addons, Some(text))
}

/// The rows of the catalogs of `addons` that need no extra, or of those that can be
/// searched with `search`.
fn rows(addons: &[(String, String)], search: Option<&str>) -> Vec<HomeRow> {
    let mut rows = Vec::new();
    for (url, name) in addons {
        let Some(addon) = Stremio::new(url) else {
            continue;
        };
        let manifest = match addon.manifest() {
            Ok(manifest) => manifest,
            Err(error) => {
                log::warn(&format!("stremio add-on \"{name}\": {error}"));
                continue;
            }
        };
        let catalogs = (manifest.catalogs.iter())
            .filter(|catalog| media_kind(&catalog.kind).is_some())
            .filter(|catalog| search.map_or(!catalog.required, |_| catalog.search));
        for catalog in catalogs {
            let title = format!("{} · {name}", catalog.name);
            let extra = search.map(|text| ("search", text));
            match addon.catalog(&catalog.kind, &catalog.id, extra) {
                Ok(titles) => {
                    log::info(&format!(
                        "stremio catalog \"{title}\": {} titles",
                        titles.len()
                    ));
                    let posters = titles
                        .iter()
                        .filter_map(|t| stremio_poster(url, t))
                        .collect();
                    rows.push(HomeRow { title, posters });
                }
                Err(error) => log::warn(&format!("stremio catalog \"{title}\": {error}")),
            }
        }
    }
    rows
}

/// A title of the add-on at `url` as a poster; `None` unless it is a movie or a series.
pub(crate) fn stremio_poster(url: &str, title: &MetaPreview) -> Option<Poster> {
    Some(Poster {
        kind: media_kind(&title.kind)?,
        tmdb_id: 0,
        stremio: Some(StremioTitle {
            addon: url.to_owned(),
            id: title.id.clone(),
        }),
        title: title.name.clone(),
        poster_url: title.poster.clone(),
        image: None,
    })
}

/// The kind of Stremio's type `kind`: `movie` or `series`.
pub(crate) fn media_kind(kind: &str) -> Option<MediaKind> {
    match kind {
        "movie" => Some(MediaKind::Movie),
        "series" => Some(MediaKind::Series),
        _ => None,
    }
}

/// Writes `stremio add-on "<name>" <done>`, or the warning; true on success.
fn report(name: &str, done: &str, result: Result<(), crate::CoreError>) -> bool {
    match result {
        Ok(()) => {
            log::info(&format!("stremio add-on \"{name}\" {done}"));
            true
        }
        Err(error) => {
            log::warn(&format!("stremio add-on: {error}"));
            false
        }
    }
}
