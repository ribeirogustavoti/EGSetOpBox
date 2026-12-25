// SPDX-License-Identifier: GPL-3.0-only
//! Catalog queries on a background thread (Chat Master D-327…D-334, D-342, D-345): a page
//! of TMDB's popular movies or series, a title's details (from TMDB or a Stremio add-on), a
//! season's episodes, a search, each answered with its posters (sent first without, then
//! with their files), and a title's streams from the Stremio add-ons that are on.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use egsob_catalog::{
    Details, IMAGE_BASE, IMAGES_DIR, ImageCache, Kind, MAX_IMAGES, TMDB_API, Tmdb,
};

use crate::catalog_script::ScriptCatalogs;
use crate::catalog_stremio::{StreamChoice, meta_details, streams};
use crate::home::{HomeRow, MediaKind, Poster, TMDB_KEY, fetch_image, poster};
use crate::log;
use crate::store::Store;
use crate::stremio::{enabled_addons, search_rows};

/// What the catalog is asked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Query {
    /// Page `page` (from 1) of the popular movies or series.
    Popular {
        /// Movies or series.
        kind: MediaKind,
        /// The page, from 1.
        page: u32,
    },
    /// The details of a movie or series.
    Details {
        /// Movie or series.
        kind: MediaKind,
        /// TMDB's id.
        id: u64,
    },
    /// The episodes of season `number` of the series `id`.
    Season {
        /// TMDB's id of the series.
        id: u64,
        /// The season's number.
        number: u32,
    },
    /// The movies and series that match the text.
    Search(String),
    /// The details of a title of a Stremio add-on (its poster says which).
    Meta(Poster),
    /// The streams of a movie or an episode: its IMDB or Stremio id, e.g. `tt1254207` or
    /// `tt0944947:1:1`.
    Streams {
        /// Movie or series.
        kind: MediaKind,
        /// The id the add-ons are asked with.
        id: String,
    },
}

/// A movie's or a series' details, with the poster and backdrop files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TitleDetails {
    /// The title as a poster.
    pub poster: Poster,
    /// The year it came out.
    pub year: Option<u16>,
    /// A movie's runtime or a series' usual episode runtime, in minutes.
    pub runtime_minutes: Option<u32>,
    /// The genres' names.
    pub genres: Vec<String>,
    /// The overview; empty when TMDB has none.
    pub overview: String,
    /// The backdrop's file, when there is one.
    pub backdrop: Option<PathBuf>,
    /// A series' seasons, specials (season 0) last.
    pub seasons: Vec<SeasonInfo>,
    /// The id the Stremio add-ons are asked for its streams with: TMDB's IMDB id, or the
    /// Stremio id; `None` when TMDB has no IMDB id.
    pub stream_id: Option<String>,
    /// A Stremio series' episodes with their season; empty for a TMDB title, whose
    /// episodes are asked by season.
    pub episodes: Vec<(u32, EpisodeInfo)>,
}

/// A season of a series.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeasonInfo {
    /// The season's number; 0 is the specials.
    pub number: u32,
    /// Its name, e.g. `Season 1`.
    pub name: String,
    /// How many episodes it has.
    pub episodes: u32,
}

/// An episode of a season.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EpisodeInfo {
    /// The episode's number in its season.
    pub number: u32,
    /// Its title.
    pub name: String,
    /// Its runtime in minutes.
    pub runtime_minutes: Option<u32>,
    /// A Stremio episode's id, asked for its streams; `None` for a TMDB episode.
    pub id: Option<String>,
}

/// What the catalog answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    /// A page of popular titles.
    Page {
        /// Movies or series.
        kind: MediaKind,
        /// The page.
        page: u32,
        /// How many pages there are.
        total_pages: u32,
        /// The titles.
        posters: Vec<Poster>,
    },
    /// A title's details.
    Details(Box<TitleDetails>),
    /// A season's episodes.
    Season {
        /// TMDB's id of the series.
        id: u64,
        /// The season's number.
        number: u32,
        /// The episodes.
        episodes: Vec<EpisodeInfo>,
    },
    /// The titles found for a search.
    Search {
        /// The text searched.
        text: String,
        /// The movies and series found on TMDB.
        posters: Vec<Poster>,
        /// A row per Stremio catalog that can be searched (D-331).
        catalogs: Vec<HomeRow>,
    },
    /// The streams found for a movie or an episode.
    Streams {
        /// The id asked.
        id: String,
        /// The streams, add-on by add-on.
        streams: Vec<StreamChoice>,
    },
    /// No TMDB API key is stored.
    NoKey,
    /// The query failed: what went wrong (never the key).
    Failed(String),
}

/// The catalog's queries, answered on their own thread in the order asked.
pub struct CatalogQueries {
    queries: Sender<Query>,
    answers: Receiver<Answer>,
}

impl CatalogQueries {
    /// Starts answering queries from TMDB with the key in `store`, with the images in
    /// `/var/lib/egsob/images`.
    #[must_use]
    pub fn start(store: Option<&Store>) -> Self {
        Self::start_with(store, ScriptCatalogs::default())
    }

    /// Starts answering as [`CatalogQueries::start`] does; the titles of `scripts`' catalogs
    /// (Chat Master D-470) get their details and streams from their add-on.
    #[must_use]
    pub fn start_with(store: Option<&Store>, scripts: ScriptCatalogs) -> Self {
        Self::start_from(
            (TMDB_API, IMAGE_BASE),
            Path::new(IMAGES_DIR),
            store,
            scripts,
        )
    }

    /// Starts answering queries from the TMDB API and image host in `tmdb` and from the
    /// Stremio add-ons in `store` that are on, with the images in `images`.
    #[must_use]
    pub fn start_from(
        tmdb: (&str, &str),
        images: &Path,
        store: Option<&Store>,
        scripts: ScriptCatalogs,
    ) -> Self {
        let (queries, asked) = mpsc::channel::<Query>();
        let (answer, answers) = mpsc::channel();
        let key = store.and_then(|store| store.secret(TMDB_KEY).ok().flatten());
        let tmdb = key.map(|key| Tmdb::with_base(tmdb.0, &key).with_images(tmdb.1));
        let addons = store.map_or_default(enabled_addons);
        let cache = ImageCache::new(images, MAX_IMAGES);
        thread::spawn(move || {
            for query in asked {
                let sent = match (query, &tmdb) {
                    (Query::Streams { kind, id }, _) => {
                        let streams =
                            (scripts.streams(&id)).unwrap_or_else(|| streams(&addons, kind, &id));
                        answer.send(Answer::Streams { id, streams }).is_ok()
                    }
                    (Query::Meta(poster), _) => match scripts.details(&cache, &poster) {
                        Some(Ok(details)) => {
                            answer.send(Answer::Details(Box::new(details))).is_ok()
                        }
                        Some(Err(error)) => failed(&poster.title, &error, &answer),
                        None => answer_meta(&cache, poster, &answer),
                    },
                    (Query::Search(text), tmdb) if tmdb.is_some() || !addons.is_empty() => {
                        search(tmdb.as_ref(), &addons, &cache, text, &answer)
                    }
                    (query, Some(tmdb)) => respond(tmdb, &cache, &query, &answer),
                    (_, None) => answer.send(Answer::NoKey).is_ok(),
                };
                if !sent {
                    return;
                }
            }
        });
        Self { queries, answers }
    }

    /// Asks `query`; its answer comes later from [`CatalogQueries::take`].
    pub fn ask(&self, query: Query) {
        self.queries.send(query).ok();
    }

    /// The next answer, or `None` when none came yet.
    #[must_use]
    pub fn take(&self) -> Option<Answer> {
        self.answers.try_recv().ok()
    }
}

/// Answers `query`; false when nobody listens any more.
fn respond(tmdb: &Tmdb, cache: &ImageCache, query: &Query, answer: &Sender<Answer>) -> bool {
    let what = format!("{query:?}");
    let result = match *query {
        Query::Popular { kind, page } => tmdb.popular(tmdb_kind(kind), page).map(|found| {
            let posters = found.titles.iter().map(poster).collect();
            let page = found.page;
            let total_pages = found.total_pages;
            with_images(cache, posters, answer, move |posters| Answer::Page {
                kind,
                page,
                total_pages,
                posters,
            })
        }),
        Query::Details { kind, id } => tmdb.details(tmdb_kind(kind), id).map(|details| {
            answer
                .send(Answer::Details(Box::new(title_details(cache, details))))
                .is_ok()
        }),
        Query::Season { id, number } => tmdb.season(id, number).map(|episodes| {
            let episodes = (episodes.into_iter())
                .map(|episode| EpisodeInfo {
                    number: episode.number,
                    name: episode.name,
                    runtime_minutes: episode.runtime_minutes,
                    id: None,
                })
                .collect();
            answer
                .send(Answer::Season {
                    id,
                    number,
                    episodes,
                })
                .is_ok()
        }),
        Query::Meta(_) | Query::Streams { .. } | Query::Search(_) => Ok(true),
    };
    result.unwrap_or_else(|error| failed(&what, &error, answer))
}

/// Answers a search for `text` on TMDB (with `tmdb`) and in the catalogs of `addons` that
/// can be searched, first without, then with the posters' files; false when nobody listens
/// any more.
fn search(
    tmdb: Option<&Tmdb>,
    addons: &[(String, String)],
    cache: &ImageCache,
    text: String,
    answer: &Sender<Answer>,
) -> bool {
    let found = tmdb.map_or_else(|| Ok(Vec::new()), |tmdb| tmdb.search(&text));
    let titles = match found {
        Ok(titles) => titles,
        Err(error) => return failed(&format!("{:?}", Query::Search(text)), &error, answer),
    };
    let mut posters: Vec<Poster> = titles.iter().map(poster).collect();
    let mut catalogs = search_rows(addons, &text);
    let make = |posters: &[Poster], catalogs: &[HomeRow]| Answer::Search {
        text: text.clone(),
        posters: posters.to_vec(),
        catalogs: catalogs.to_vec(),
    };
    if answer.send(make(&posters, &catalogs)).is_err() {
        return false;
    }
    let shown = catalogs.iter_mut().flat_map(|row| row.posters.iter_mut());
    for poster in posters.iter_mut().chain(shown) {
        poster.image = fetch_image(cache, poster.poster_url.as_deref());
    }
    answer.send(make(&posters, &catalogs)).is_ok()
}

/// Answers the details of the Stremio title `poster`; false when nobody listens any more.
fn answer_meta(cache: &ImageCache, poster: Poster, answer: &Sender<Answer>) -> bool {
    let what = poster.title.clone();
    match meta_details(cache, poster) {
        Ok(details) => answer.send(Answer::Details(Box::new(details))).is_ok(),
        Err(error) => failed(&what, &error, answer),
    }
}

/// Writes `catalog: <error>` and answers that `what` failed; false when nobody listens.
fn failed(what: &str, error: &dyn std::fmt::Display, answer: &Sender<Answer>) -> bool {
    log::warn(&format!("catalog: {error}"));
    answer
        .send(Answer::Failed(format!("{what}: {error}")))
        .is_ok()
}

/// Sends `make(posters)`, then again once the posters' files are there; false when nobody
/// listens any more.
fn with_images(
    cache: &ImageCache,
    mut posters: Vec<Poster>,
    answer: &Sender<Answer>,
    make: impl Fn(Vec<Poster>) -> Answer,
) -> bool {
    if answer.send(make(posters.clone())).is_err() {
        return false;
    }
    for poster in &mut posters {
        poster.image = fetch_image(cache, poster.poster_url.as_deref());
    }
    answer.send(make(posters)).is_ok()
}

/// TMDB's details as core's, with the poster and backdrop files.
fn title_details(cache: &ImageCache, details: Details) -> TitleDetails {
    let mut shown = poster(&details.title);
    shown.image = fetch_image(cache, shown.poster_url.as_deref());
    TitleDetails {
        poster: shown,
        year: details.title.year,
        runtime_minutes: details.runtime_minutes,
        genres: details.genres,
        overview: details.title.overview,
        backdrop: fetch_image(cache, details.title.backdrop_url.as_deref()),
        stream_id: details.imdb_id,
        episodes: Vec::new(),
        seasons: (details.seasons.into_iter())
            .map(|season| SeasonInfo {
                number: season.number,
                name: season.name,
                episodes: season.episodes,
            })
            .collect(),
    }
}

/// TMDB's kind of `kind`.
fn tmdb_kind(kind: MediaKind) -> Kind {
    match kind {
        MediaKind::Movie => Kind::Movie,
        MediaKind::Series => Kind::Series,
    }
}
