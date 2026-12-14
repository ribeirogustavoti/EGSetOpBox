// SPDX-License-Identifier: GPL-3.0-only
//! The TMDB API v3 (Chat Master D-328): popular movies and series, in English.

use std::time::Duration;

use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::CatalogError;

/// TMDB's API.
pub const TMDB_API: &str = "https://api.themoviedb.org/3";

/// Where TMDB's images come from (D-329).
pub const IMAGE_BASE: &str = "https://image.tmdb.org/t/p";

/// Posters are 342 px wide (D-329).
const POSTER_SIZE: &str = "w342";

/// Backdrops are 780 px wide (D-329).
const BACKDROP_SIZE: &str = "w780";

/// The language of titles and overviews (D-328).
const LANGUAGE: &str = "en-US";

/// How long a request may take.
const TIMEOUT: Duration = Duration::from_secs(10);

/// The most of an answer that is read: 4 MiB.
const MAX_ANSWER: u64 = 4 * 1024 * 1024;

/// A movie or a series.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A movie.
    Movie,
    /// A series (TMDB's `tv`).
    Series,
}

impl Kind {
    /// The kind's word in TMDB's paths.
    pub(crate) fn path(self) -> &'static str {
        match self {
            Self::Movie => "movie",
            Self::Series => "tv",
        }
    }
}

/// A movie or a series as TMDB lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TmdbTitle {
    /// Movie or series.
    pub kind: Kind,
    /// TMDB's id.
    pub id: u64,
    /// The title (a series' name).
    pub name: String,
    /// The year of release or of the first episode.
    pub year: Option<u16>,
    /// The poster's URL.
    pub poster_url: Option<String>,
    /// The backdrop's URL.
    pub backdrop_url: Option<String>,
    /// The overview; empty when TMDB has none.
    pub overview: String,
}

/// One page of a TMDB list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    /// The titles of the page.
    pub titles: Vec<TmdbTitle>,
    /// The page's number, from 1.
    pub page: u32,
    /// How many pages there are.
    pub total_pages: u32,
}

/// TMDB with an API key. The key is sent only to TMDB and never shown.
pub struct Tmdb {
    base: String,
    key: String,
    pub(crate) images: String,
    agent: ureq::Agent,
}

impl Tmdb {
    /// TMDB at [`TMDB_API`] with `key`.
    #[must_use]
    pub fn new(key: &str) -> Self {
        Self::with_base(TMDB_API, key)
    }

    /// TMDB at `base` (a test server) with `key`; images from [`IMAGE_BASE`].
    #[must_use]
    pub fn with_base(base: &str, key: &str) -> Self {
        let agent = ureq::Agent::config_builder()
            .timeout_global(Some(TIMEOUT))
            .build()
            .into();
        Self {
            base: base.trim_end_matches('/').to_owned(),
            key: key.to_owned(),
            images: IMAGE_BASE.to_owned(),
            agent,
        }
    }

    /// The same, with images from `base` (a test server) instead of [`IMAGE_BASE`].
    #[must_use]
    pub fn with_images(mut self, base: &str) -> Self {
        base.trim_end_matches('/').clone_into(&mut self.images);
        self
    }

    /// Page `page` (from 1) of the popular movies or series.
    ///
    /// # Errors
    ///
    /// [`CatalogError::Http`] when the request fails, [`CatalogError::Json`] when the answer
    /// is not a TMDB list.
    pub fn popular(&self, kind: Kind, page: u32) -> Result<Page, CatalogError> {
        let page_text = page.to_string();
        let raw: RawPage =
            self.get(&format!("{}/popular", kind.path()), &[("page", &page_text)])?;
        Ok(Page {
            titles: raw
                .results
                .into_iter()
                .filter_map(|title| title.into_title(Some(kind), &self.images))
                .collect(),
            page: raw.page,
            total_pages: raw.total_pages,
        })
    }

    /// The JSON answer of `path` with `query`, the key and the language.
    pub(crate) fn get<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, &str)],
    ) -> Result<T, CatalogError> {
        let mut request = self
            .agent
            .get(format!("{}/{path}", self.base))
            .query("api_key", &self.key)
            .query("language", LANGUAGE);
        for (name, value) in query {
            request = request.query(*name, *value);
        }
        let mut response = request.call().map_err(|error| CatalogError::Http {
            what: path.to_owned(),
            message: error.to_string(),
        })?;
        let text = response
            .body_mut()
            .with_config()
            .limit(MAX_ANSWER)
            .read_to_string()
            .map_err(|error| CatalogError::Http {
                what: path.to_owned(),
                message: error.to_string(),
            })?;
        serde_json::from_str(&text).map_err(|error| CatalogError::Json {
            what: path.to_owned(),
            message: error.to_string(),
        })
    }
}

/// A page as TMDB sends it.
#[derive(Deserialize)]
struct RawPage {
    page: u32,
    total_pages: u32,
    results: Vec<RawTitle>,
}

/// A movie, a series or a person as TMDB sends it.
#[derive(Deserialize)]
pub(crate) struct RawTitle {
    id: u64,
    title: Option<String>,
    name: Option<String>,
    release_date: Option<String>,
    first_air_date: Option<String>,
    poster_path: Option<String>,
    backdrop_path: Option<String>,
    #[serde(default)]
    overview: String,
    media_type: Option<String>,
}

impl RawTitle {
    /// The title, of `kind` or of its `media_type`, with its images under `images`; `None`
    /// for a person or without a name.
    pub(crate) fn into_title(self, kind: Option<Kind>, images: &str) -> Option<TmdbTitle> {
        let kind = match (kind, self.media_type.as_deref()) {
            (Some(kind), _) => kind,
            (None, Some("movie")) => Kind::Movie,
            (None, Some("tv")) => Kind::Series,
            (None, _) => return None,
        };
        let name = match kind {
            Kind::Movie => self.title,
            Kind::Series => self.name,
        }?;
        let date = match kind {
            Kind::Movie => self.release_date,
            Kind::Series => self.first_air_date,
        };
        Some(TmdbTitle {
            kind,
            id: self.id,
            name,
            year: date.as_deref().and_then(year),
            poster_url: self
                .poster_path
                .map(|path| format!("{images}/{POSTER_SIZE}{path}")),
            backdrop_url: self
                .backdrop_path
                .map(|path| format!("{images}/{BACKDROP_SIZE}{path}")),
            overview: self.overview,
        })
    }
}

/// The year of a `YYYY-MM-DD` date.
fn year(date: &str) -> Option<u16> {
    date.get(..4).and_then(|year| year.parse().ok())
}
