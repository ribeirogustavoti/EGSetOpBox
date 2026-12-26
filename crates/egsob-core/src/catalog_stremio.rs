// SPDX-License-Identifier: GPL-3.0-only
//! The catalog's Stremio answers (Chat Master D-330, D-333, D-334): a title's details from
//! its add-on's meta, and a title's streams from every add-on that is on, grouped by add-on
//! in the add-ons' order, each with the lines its add-on gives (D-482, D-489).

use std::collections::BTreeMap;
use std::thread;

use egsob_catalog::{CatalogError, ImageCache, Meta, StreamTarget, Stremio};

use crate::catalog::{EpisodeInfo, SeasonInfo, TitleDetails};
use crate::home::{MediaKind, Poster, fetch_image};
use crate::log;
use crate::stream_text::clean;
use crate::test_media::TestSource;
use crate::torrent::TorrentSource;

/// A stream of a title, from one add-on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StreamChoice {
    /// The add-on's name.
    pub addon: String,
    /// The stream's name lines, or the add-on's name when the stream has none.
    pub name: String,
    /// The stream's title (or description) lines.
    pub title: String,
    /// What plays it.
    pub source: Option<TestSource>,
}

impl StreamChoice {
    /// The stream `name`/`title` of `addon`, their lines kept without emoji (D-489).
    pub(crate) fn new(addon: &str, name: &str, title: &str, source: Option<TestSource>) -> Self {
        let name = clean(name);
        Self {
            addon: addon.to_owned(),
            name: if name.is_empty() { clean(addon) } else { name },
            title: clean(title),
            source,
        }
    }
}

/// Stremio's type of `kind`.
pub(crate) fn stremio_kind(kind: MediaKind) -> &'static str {
    match kind {
        MediaKind::Movie => "movie",
        MediaKind::Series => "series",
    }
}

/// The details of the Stremio title `poster`: from its add-on's meta when the add-on has
/// one for it, else from the poster itself (D-330); with the poster and background files.
pub(crate) fn meta_details(
    cache: &ImageCache,
    mut poster: Poster,
) -> Result<TitleDetails, CatalogError> {
    let title = poster.stremio.clone().ok_or_else(|| CatalogError::Http {
        what: poster.title.clone(),
        message: "not a Stremio title".to_owned(),
    })?;
    let addon = Stremio::new(&title.addon).ok_or_else(|| CatalogError::Http {
        what: title.addon.clone(),
        message: "not a manifest URL".to_owned(),
    })?;
    let kind = stremio_kind(poster.kind);
    let meta = if addon.manifest()?.answers("meta", kind, &title.id) {
        Some(addon.meta(kind, &title.id)?)
    } else {
        None
    };
    if let Some(meta) = &meta {
        poster.title.clone_from(&meta.preview.name);
        poster.poster_url = meta.preview.poster.clone().or(poster.poster_url);
    }
    poster.image = fetch_image(cache, poster.poster_url.as_deref());
    let mut details = TitleDetails {
        poster,
        year: None,
        runtime_minutes: None,
        genres: Vec::new(),
        overview: String::new(),
        backdrop: None,
        seasons: Vec::new(),
        stream_id: Some(title.id),
        episodes: Vec::new(),
    };
    if let Some(meta) = meta {
        fill(cache, &mut details, meta);
    }
    Ok(details)
}

/// Puts `meta`'s facts, background and episodes in `details`.
pub(crate) fn fill(cache: &ImageCache, details: &mut TitleDetails, meta: Meta) {
    details.year = meta.year;
    details.runtime_minutes = meta.runtime_minutes;
    details.genres = meta.genres;
    details.overview = meta.overview;
    details.backdrop = fetch_image(cache, meta.background.as_deref());
    let mut seasons: BTreeMap<u32, u32> = BTreeMap::new();
    for video in meta.videos {
        let (Some(season), Some(number)) = (video.season, video.episode) else {
            continue;
        };
        *seasons.entry(season).or_default() += 1;
        let episode = EpisodeInfo {
            number,
            name: video.name,
            runtime_minutes: None,
            id: Some(video.id),
        };
        details.episodes.push((season, episode));
    }
    // Specials (season 0) last, as TMDB's seasons.
    let (specials, numbered): (Vec<_>, Vec<_>) = seasons.into_iter().partition(|(n, _)| *n == 0);
    details.seasons = (numbered.into_iter().chain(specials))
        .map(|(number, episodes)| SeasonInfo {
            number,
            name: if number == 0 {
                "Specials".to_owned()
            } else {
                format!("Season {number}")
            },
            episodes,
        })
        .collect();
}

/// The streams of title (or episode) `id` of `kind` from every add-on of `addons` (manifest
/// URL, name) that answers streams for it, asked in parallel (D-333); a link to open
/// elsewhere is left out (D-334). An add-on that fails writes a warning.
pub(crate) fn streams(addons: &[(String, String)], kind: MediaKind, id: &str) -> Vec<StreamChoice> {
    let kind = stremio_kind(kind);
    thread::scope(|scope| {
        let asked: Vec<_> = (addons.iter())
            .map(|(url, name)| scope.spawn(move || addon_streams(url, name, kind, id)))
            .collect();
        asked
            .into_iter()
            .filter_map(|asked| asked.join().ok())
            .flatten()
            .collect()
    })
}

/// The streams of one add-on; none when it does not answer for `id` or fails.
fn addon_streams(url: &str, name: &str, kind: &str, id: &str) -> Vec<StreamChoice> {
    let Some(addon) = Stremio::new(url) else {
        return Vec::new();
    };
    let found = addon.manifest().and_then(|manifest| {
        if manifest.answers("stream", kind, id) {
            addon.streams(kind, id)
        } else {
            Ok(Vec::new())
        }
    });
    let found = found.unwrap_or_else(|error| {
        log::warn(&format!("stremio add-on \"{name}\": {error}"));
        Vec::new()
    });
    (found.into_iter())
        .filter_map(|stream| {
            let source = match stream.target {
                StreamTarget::Url(url) => Some(TestSource::Url(url)),
                StreamTarget::YouTube(id) => Some(TestSource::Video(id)),
                StreamTarget::Torrent(target) => Some(TestSource::Torrent(TorrentSource {
                    info_hash: target.info_hash,
                    file_index: target.file_index,
                    trackers: target.trackers,
                })),
                StreamTarget::External(_) => return None,
            };
            Some(StreamChoice::new(name, &stream.name, &stream.title, source))
        })
        .collect()
}
