// SPDX-License-Identifier: GPL-3.0-only
//! The library (Chat Master D-335): where a movie or an episode was left, whether to offer
//! to resume it, and the titles watched to their end.

use std::time::Duration;

use egsob_data::{Progress, ProgressEntry};

use crate::catalog_stremio::stremio_kind;
use crate::error::CoreError;
use crate::home::MediaKind;
use crate::store::Store;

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

impl Store {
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
