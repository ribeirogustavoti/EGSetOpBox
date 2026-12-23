// SPDX-License-Identifier: GPL-3.0-only
//! Subtitles found online for the movie or episode playing (Chat Master D-40): from
//! `OpenSubtitles` with the box's key, and from the Stremio add-ons that are on, in the
//! box's languages (D-29), asked on a background thread when the options open.

mod fetch;
#[cfg(test)]
mod tests;

pub use fetch::{Fetched, SubtitleFetch};

use std::sync::mpsc::{self, Receiver};
use std::thread;

use egsob_catalog::Stremio;
use egsob_subtitles::{OPENSUBTITLES_API, OpenSubtitles, Query};

use crate::catalog_stremio::stremio_kind;
use crate::languages::language;
use crate::library::Watch;
use crate::log;
use crate::store::Store;
use crate::stremio::enabled_addons;

/// The subtitle service's key's name in the store (D-274).
pub(crate) const OPENSUBTITLES_KEY: &str = "opensubtitles.api_key";

/// The languages asked from `OpenSubtitles`, in its codes.
const LANGUAGES: [&str; 4] = ["pt-br", "en", "fr", "nl"];

/// What the box tells `OpenSubtitles` it is.
pub(crate) const USER_AGENT: &str = concat!("EGSetOpBox v", env!("CARGO_PKG_VERSION"));

/// Where a subtitle found online comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SubtitleSource {
    /// `OpenSubtitles`' file.
    OpenSubtitles(u64),
    /// A Stremio add-on's file.
    Stremio {
        /// The add-on's manifest URL.
        addon: String,
        /// The file's URL.
        url: String,
    },
}

/// A subtitle found online.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OnlineSubtitle {
    /// Its language's tag, e.g. `pt-BR` or `eng`.
    pub language: String,
    /// What the list shows beside it: the release, or the add-on's name.
    pub label: String,
    /// Where it comes from.
    pub source: SubtitleSource,
}

/// The search on its thread.
pub struct SubtitleSearch {
    receiver: Receiver<Vec<OnlineSubtitle>>,
}

impl SubtitleSearch {
    /// Starts searching for `watch`'s subtitles with the key and the add-ons in `store`.
    #[must_use]
    pub fn start(store: Option<&Store>, watch: &Watch) -> Self {
        let key = store.and_then(|store| store.secret(OPENSUBTITLES_KEY).ok().flatten());
        let addons = store.map_or_else(Vec::new, enabled_addons);
        let (sender, receiver) = mpsc::channel();
        let (media_id, kind) = (watch.media_id.clone(), stremio_kind(watch.kind));
        thread::spawn(move || {
            let mut found = key.map_or_else(Vec::new, |key| opensubtitles(&key, &media_id));
            found.extend(stremio(&addons, kind, &media_id));
            found.sort_by_key(|subtitle| language(&subtitle.language));
            // Nobody waits any more when the options closed.
            sender.send(found).ok();
        });
        Self { receiver }
    }

    /// The subtitles found, once the search ended; the box's languages only, in its order
    /// (`OpenSubtitles`' most downloaded first, then the add-ons').
    #[must_use]
    pub fn poll(&self) -> Option<Vec<OnlineSubtitle>> {
        self.receiver.try_recv().ok()
    }
}

/// `OpenSubtitles`' query of `media_id` (`movie:tt…` or `series:tt…:<season>:<episode>`);
/// `None` for an id that is not IMDB's.
pub(crate) fn query(media_id: &str) -> Option<Query> {
    let (kind, rest) = media_id.split_once(':')?;
    let mut parts = rest.split(':');
    let imdb = parts.next()?.strip_prefix("tt")?.parse().ok()?;
    let episode = match kind {
        "movie" => None,
        "series" => Some((parts.next()?.parse().ok()?, parts.next()?.parse().ok()?)),
        _ => return None,
    };
    Some(Query { imdb, episode })
}

/// The Stremio id of `media_id`: what follows its kind.
fn stremio_id(media_id: &str) -> &str {
    media_id.split_once(':').map_or(media_id, |(_, id)| id)
}

/// `OpenSubtitles`' files for `media_id`; none when it fails (a warning).
fn opensubtitles(key: &str, media_id: &str) -> Vec<OnlineSubtitle> {
    let Some(query) = query(media_id) else {
        return Vec::new();
    };
    let api = OpenSubtitles::new(OPENSUBTITLES_API, key, USER_AGENT);
    match api.search(&query, &LANGUAGES) {
        Ok(found) => (found.into_iter())
            .map(|found| OnlineSubtitle {
                language: found.language,
                label: found.release,
                source: SubtitleSource::OpenSubtitles(found.file_id),
            })
            .collect(),
        Err(error) => {
            log::warn(&format!("opensubtitles: {error}"));
            Vec::new()
        }
    }
}

/// The subtitles of the `addons` (manifest URL, name) that answer for `media_id`, in the
/// box's languages; an add-on that fails writes a warning.
fn stremio(addons: &[(String, String)], kind: &str, media_id: &str) -> Vec<OnlineSubtitle> {
    let id = stremio_id(media_id);
    let mut found = Vec::new();
    for (url, name) in addons {
        let Some(addon) = Stremio::new(url) else {
            continue;
        };
        let answer = addon.manifest().and_then(|manifest| {
            if manifest.answers("subtitles", kind, id) {
                addon.subtitles(kind, id)
            } else {
                Ok(Vec::new())
            }
        });
        match answer {
            Ok(subtitles) => found.extend(
                (subtitles.into_iter())
                    .filter(|subtitle| language(&subtitle.lang).is_some())
                    .map(|subtitle| OnlineSubtitle {
                        language: subtitle.lang,
                        label: name.clone(),
                        source: SubtitleSource::Stremio {
                            addon: url.clone(),
                            url: subtitle.url,
                        },
                    }),
            ),
            Err(error) => log::warn(&format!("stremio add-on \"{name}\": {error}")),
        }
    }
    found
}
