// SPDX-License-Identifier: GPL-3.0-only
//! The library (Chat Master D-335): where a movie or an episode was left, whether to offer
//! to resume it, the titles watched to their end, and the Continue watching row (D-327).

use std::collections::HashSet;
use std::time::Duration;

use egsob_catalog::{Stremio, StremioManifest};
use egsob_data::{Progress, ProgressEntry};

use crate::catalog_stremio::stremio_kind;
use crate::error::CoreError;
use crate::home::{HomeRow, MediaKind, Poster, StremioTitle};
use crate::log;
use crate::store::Store;
use crate::stremio::media_kind;

/// The title of Home's first row.
pub const CONTINUE_WATCHING: &str = "Continue watching";

/// Titles at most in Continue watching.
const CONTINUE_MAX: usize = 20;

/// Positions read to find them: a series may have several episodes in progress.
const READ_MAX: usize = 200;

/// How often the position is saved while a title plays.
pub const SAVE_EVERY: Duration = Duration::from_secs(10);

/// Below this share of the duration, a position is not saved and not offered to resume.
const STARTED: f64 = 0.02;

/// Past this share of the duration, the title counts as watched.
const WATCHED: f64 = 0.90;

/// A movie or an episode being watched, and its title as Continue watching shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Watch {
    /// `movie:<id>` or `series:<id>:<season>:<episode>`, with the title's id for the
    /// Stremio add-ons (an IMDB id from TMDB).
    pub media_id: String,
    /// Movie or series.
    pub kind: MediaKind,
    /// The movie's or the series' title.
    pub title: String,
    /// The poster's URL.
    pub poster_url: Option<String>,
    /// TMDB's id; 0 for a title of a Stremio add-on.
    pub tmdb_id: u64,
}

/// Where a title of Continue watching was left (M11): the share of it watched, and for a
/// series the episode in progress.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Left {
    /// The position over the duration, from 0 to 1.
    pub share: f64,
    /// A series' episode in progress: its season and its number.
    pub episode: Option<(u32, u32)>,
}

/// What saving a position did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Saved {
    /// Nothing: no duration, or before 2 % of it.
    Nothing,
    /// The position was saved.
    Progress,
    /// Past 90 %: the title went to the history and its position was removed.
    Watched,
}

/// The media id of the movie `id`, e.g. `movie:tt1254207`.
#[must_use]
pub fn movie_id(id: &str) -> String {
    format!("movie:{id}")
}

/// The media id of episode `episode` of season `season` of the series `id`, e.g.
/// `series:tt0944947:1:1`.
#[must_use]
pub fn episode_id(id: &str, season: u32, episode: u32) -> String {
    format!("series:{id}:{season}:{episode}")
}

/// The title's id in a media id: `tt0944947` for `series:tt0944947:1:1`.
fn title_id(media_id: &str) -> Option<&str> {
    if let Some(id) = media_id.strip_prefix("movie:") {
        return Some(id);
    }
    let rest = media_id.strip_prefix("series:")?;
    rest.rsplitn(3, ':').nth(2)
}

/// The titles in progress in `store`, most recent first: one per movie or series, at most
/// 20; none when they cannot be read (a warning in the journal).
pub(crate) fn in_progress(store: &Store) -> Vec<ProgressEntry> {
    let recent = Progress::new(store.database()).recent(READ_MAX);
    let entries = recent.unwrap_or_else(|error| {
        log::warn(&format!("continue watching: {error}"));
        Vec::new()
    });
    let mut seen = HashSet::new();
    (entries.into_iter())
        .filter(|entry| {
            title_id(&entry.media_id)
                .is_some_and(|id| seen.insert((entry.kind.clone(), id.to_owned())))
        })
        .take(CONTINUE_MAX)
        .collect()
}

/// The Continue watching row of `entries`, without the posters' files: a TMDB title when
/// `tmdb` (a key is stored), a Stremio title when one of `addons` answers its meta;
/// the others are left out. `None` when no title is left.
pub(crate) fn continue_row(
    entries: &[ProgressEntry],
    tmdb: bool,
    addons: &[(String, String)],
) -> Option<HomeRow> {
    let stremio = entries.iter().any(|entry| entry.tmdb_id == 0);
    let manifests: Vec<Option<StremioManifest>> = (addons.iter())
        .filter(|_| stremio)
        .map(|(url, _)| Stremio::new(url).and_then(|addon| addon.manifest().ok()))
        .collect();
    let posters: Vec<Poster> = (entries.iter())
        .filter_map(|entry| {
            let kind = media_kind(&entry.kind)?;
            let id = title_id(&entry.media_id)?;
            let stremio = match entry.tmdb_id {
                0 => Some(meta_addon(addons, &manifests, &entry.kind, id)?),
                _ if tmdb => None,
                _ => return None,
            };
            Some(Poster {
                kind,
                tmdb_id: entry.tmdb_id,
                stremio,
                title: entry.title.clone(),
                poster_url: entry.poster_url.clone(),
                image: None,
            })
        })
        .collect();
    (!posters.is_empty()).then(|| HomeRow {
        title: CONTINUE_WATCHING.to_owned(),
        posters,
    })
}

/// Whether `entry` is the movie or series of `poster`: the same TMDB id, or the same
/// Stremio id.
fn same_title(entry: &ProgressEntry, poster: &Poster) -> bool {
    if media_kind(&entry.kind) != Some(poster.kind) {
        return false;
    }
    match &poster.stremio {
        Some(stremio) => entry.tmdb_id == 0 && title_id(&entry.media_id) == Some(&stremio.id),
        None => entry.tmdb_id != 0 && entry.tmdb_id == poster.tmdb_id,
    }
}

/// The season and the episode of `series:<id>:<season>:<episode>`.
fn episode_of(media_id: &str) -> Option<(u32, u32)> {
    let mut parts = media_id.strip_prefix("series:")?.rsplitn(3, ':');
    let episode = parts.next()?.parse().ok()?;
    let season = parts.next()?.parse().ok()?;
    Some((season, episode))
}

/// The first of `addons` whose manifest (in `manifests`, when it could be read) answers the
/// meta of the title `id` of Stremio type `kind`.
fn meta_addon(
    addons: &[(String, String)],
    manifests: &[Option<StremioManifest>],
    kind: &str,
    id: &str,
) -> Option<StremioTitle> {
    let (url, _) = (addons.iter().zip(manifests))
        .find(|(_, manifest)| (manifest.as_ref()).is_some_and(|m| m.answers("meta", kind, id)))?
        .0;
    Some(StremioTitle {
        addon: url.clone(),
        id: id.to_owned(),
    })
}

impl Store {
    /// Where each of `posters` was left: its movie's or series' most recent position;
    /// `None` for a title without one or with no duration.
    #[must_use]
    pub fn left_at(&self, posters: &[Poster]) -> Vec<Option<Left>> {
        let entries = in_progress(self);
        (posters.iter())
            .map(|poster| {
                let entry = entries.iter().find(|entry| same_title(entry, poster))?;
                let share = entry.position_s / entry.duration_s.filter(|d| *d > 0.0)?;
                Some(Left {
                    share: share.clamp(0.0, 1.0),
                    episode: episode_of(&entry.media_id),
                })
            })
            .collect()
    }

    /// Where `media_id` was left, in seconds, when it is between 2 % and 90 % of its
    /// duration; `None` otherwise or when it cannot be read.
    #[must_use]
    pub fn resume_at(&self, media_id: &str) -> Option<f64> {
        let entry = Progress::new(self.database()).get(media_id).ok()??;
        let share = entry.position_s / entry.duration_s.filter(|d| *d > 0.0)?;
        (STARTED..=WATCHED)
            .contains(&share)
            .then_some(entry.position_s)
    }

    /// Adds `watch` to the history, watched at `at` (seconds since 1970), and removes its
    /// position.
    ///
    /// # Errors
    ///
    /// When the database cannot be written.
    pub fn mark_watched(&self, watch: &Watch, at: i64) -> Result<(), CoreError> {
        (Progress::new(self.database()).watched(&watch.media_id, &watch.title, at))
            .map_err(CoreError::service)
    }

    /// Saves `position` of `duration` (seconds) of `watch` at `at` (seconds since 1970):
    /// nothing before 2 % or without a duration; past 90 % the title is watched.
    ///
    /// # Errors
    ///
    /// When the database cannot be written.
    pub fn save_progress(
        &self,
        watch: &Watch,
        position: f64,
        duration: Option<f64>,
        at: i64,
    ) -> Result<Saved, CoreError> {
        let Some(duration) = duration.filter(|duration| *duration > 0.0) else {
            return Ok(Saved::Nothing);
        };
        let progress = Progress::new(self.database());
        let share = position / duration;
        if share > WATCHED {
            self.mark_watched(watch, at)?;
            return Ok(Saved::Watched);
        }
        if share < STARTED {
            return Ok(Saved::Nothing);
        }
        progress
            .save(&ProgressEntry {
                media_id: watch.media_id.clone(),
                position_s: position,
                duration_s: Some(duration),
                updated_at: at,
                kind: stremio_kind(watch.kind).to_owned(),
                title: watch.title.clone(),
                poster_url: watch.poster_url.clone(),
                tmdb_id: watch.tmdb_id,
            })
            .map_err(CoreError::service)?;
        Ok(Saved::Progress)
    }
}
