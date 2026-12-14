// SPDX-License-Identifier: GPL-3.0-only
//! A title's details, a season's episodes and search on TMDB (Chat Master D-328, D-330,
//! D-331).

use serde::Deserialize;

use crate::CatalogError;
use crate::tmdb::{Kind, RawTitle, Tmdb, TmdbTitle};

/// A movie's or a series' details.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Details {
    /// What the lists show of it.
    pub title: TmdbTitle,
    /// A movie's runtime or a series' usual episode runtime, in minutes.
    pub runtime_minutes: Option<u32>,
    /// The genres' names.
    pub genres: Vec<String>,
    /// The id on the Internet Movie Database (`tt…`), which Stremio add-ons use.
    pub imdb_id: Option<String>,
    /// A series' seasons, specials (season 0) last; empty for a movie.
    pub seasons: Vec<Season>,
}

/// A season of a series.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Season {
    /// The season's number; 0 is the specials.
    pub number: u32,
    /// Its name, e.g. `Season 1`.
    pub name: String,
    /// How many episodes it has.
    pub episodes: u32,
}

/// An episode of a season.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Episode {
    /// The episode's number in its season.
    pub number: u32,
    /// Its title.
    pub name: String,
    /// Its overview; empty when TMDB has none.
    pub overview: String,
    /// Its runtime in minutes.
    pub runtime_minutes: Option<u32>,
}

impl Tmdb {
    /// The details of the movie or series `id`, with its Internet Movie Database id.
    ///
    /// # Errors
    ///
    /// [`CatalogError::Http`] when the request fails, [`CatalogError::Json`] when the answer
    /// is not TMDB's details.
    pub fn details(&self, kind: Kind, id: u64) -> Result<Details, CatalogError> {
        let path = format!("{}/{id}", kind.path());
        let raw: RawDetails = self.get(&path, &[("append_to_response", "external_ids")])?;
        let runtime = raw
            .runtime
            .or_else(|| raw.episode_run_time.first().copied());
        let mut seasons: Vec<Season> = raw
            .seasons
            .into_iter()
            .map(|season| Season {
                number: season.season_number,
                name: season.name,
                episodes: season.episode_count,
            })
            .collect();
        seasons.sort_by_key(|season| (season.number == 0, season.number));
        let title = raw
            .title
            .into_title(Some(kind), &self.images)
            .ok_or_else(|| CatalogError::Json {
                what: path.clone(),
                message: "no title".to_owned(),
            })?;
        Ok(Details {
            title,
            runtime_minutes: runtime.filter(|minutes| *minutes > 0),
            genres: raw.genres.into_iter().map(|genre| genre.name).collect(),
            imdb_id: raw
                .external_ids
                .and_then(|ids| ids.imdb_id)
                .filter(|id| !id.is_empty()),
            seasons,
        })
    }

    /// The episodes of season `number` of the series `id`.
    ///
    /// # Errors
    ///
    /// [`CatalogError::Http`] when the request fails, [`CatalogError::Json`] when the answer
    /// is not a TMDB season.
    pub fn season(&self, id: u64, number: u32) -> Result<Vec<Episode>, CatalogError> {
        let raw: RawSeason = self.get(&format!("tv/{id}/season/{number}"), &[])?;
        Ok(raw
            .episodes
            .into_iter()
            .map(|episode| Episode {
                number: episode.episode_number,
                name: episode.name,
                overview: episode.overview,
                runtime_minutes: episode.runtime,
            })
            .collect())
    }

    /// The movies and series that match `text` (people are left out).
    ///
    /// # Errors
    ///
    /// [`CatalogError::Http`] when the request fails, [`CatalogError::Json`] when the answer
    /// is not a TMDB list.
    pub fn search(&self, text: &str) -> Result<Vec<TmdbTitle>, CatalogError> {
        let raw: RawResults = self.get("search/multi", &[("query", text)])?;
        Ok(raw
            .results
            .into_iter()
            .filter_map(|title| title.into_title(None, &self.images))
            .collect())
    }
}

#[derive(Deserialize)]
struct RawDetails {
    #[serde(flatten)]
    title: RawTitle,
    runtime: Option<u32>,
    #[serde(default)]
    episode_run_time: Vec<u32>,
    #[serde(default)]
    genres: Vec<RawGenre>,
    external_ids: Option<RawExternalIds>,
    #[serde(default)]
    seasons: Vec<RawSeasonSummary>,
}

#[derive(Deserialize)]
struct RawGenre {
    name: String,
}

#[derive(Deserialize)]
struct RawExternalIds {
    imdb_id: Option<String>,
}

#[derive(Deserialize)]
struct RawSeasonSummary {
    season_number: u32,
    name: String,
    #[serde(default)]
    episode_count: u32,
}

#[derive(Deserialize)]
struct RawSeason {
    episodes: Vec<RawEpisode>,
}

#[derive(Deserialize)]
struct RawEpisode {
    episode_number: u32,
    name: String,
    #[serde(default)]
    overview: String,
    runtime: Option<u32>,
}

#[derive(Deserialize)]
struct RawResults {
    results: Vec<RawTitle>,
}
