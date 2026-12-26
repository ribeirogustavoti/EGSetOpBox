// SPDX-License-Identifier: GPL-3.0-only
//! A title's details and their focus (Chat Master D-330, D-342): a movie's `Play`, or a
//! series' seasons and the focused season's episodes; a Stremio add-on's title has its
//! details and episodes from the add-on's meta (D-345). OK on `Play` or an episode asks
//! the Stremio add-ons for its streams and lists them over the details; OK on a stream
//! plays it, its position saved as the movie's or the episode's, after offering to resume
//! it where it was left (D-335). Pure state, tested without a window.

use egsob_core::{
    Action, EpisodeInfo, MediaKind, Poster, Query, StreamChoice, StremioTitle, TestItem,
    TitleDetails, Watch, episode_id, log, movie_id,
};

/// Shown when no add-on has a stream for the movie or episode (D-334, D-342).
pub const NO_STREAMS: &str = "No streams found";

/// Shown while the add-ons are asked for streams.
pub const FINDING: &str = "Finding streams…";

/// Season or episode lines on screen.
pub const LINES: usize = 6;

/// Stream rows on screen (D-488).
pub const STREAM_ROWS: usize = 4;

mod find;
mod lines;
mod resume;
mod stream_list;

use find::Find;
pub use lines::{Columns, episode_line, facts, stream_columns};
use resume::Resume;
use stream_list::StreamList;

/// What a key on the details asks of Home.
#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    /// Nothing more.
    Stay,
    /// Close the details (Back).
    Close,
    /// Ask the catalog.
    Ask(Query),
    /// This stream was picked: Home offers to resume it ([`DetailsState::offer_resume`])
    /// or plays it.
    Pick(Play),
    /// Play this stream on its own (D-345).
    Play(Play),
}

/// A stream to play on its own, and the movie or episode to save its position as (D-335).
#[derive(Debug, Clone, PartialEq)]
pub struct Play {
    /// The stream, with the title's name.
    pub item: TestItem,
    /// The movie or the episode.
    pub watch: Watch,
    /// Where to start, in seconds; `None` from the start.
    pub start: Option<f64>,
}

/// The details shown: the title, its details once they come, and the focus.
#[derive(Debug, Clone, PartialEq)]
pub struct DetailsState {
    kind: MediaKind,
    id: u64,
    stremio: Option<StremioTitle>,
    title: String,
    info: Option<TitleDetails>,
    season: usize,
    in_episodes: bool,
    /// The season the episodes are of, and the episodes.
    episodes: Option<(u32, Vec<EpisodeInfo>)>,
    episode: usize,
    /// The id the streams were asked for, and the streams once they came.
    streams: Option<(String, Option<StreamList>)>,
    /// The media id of the movie or the episode the streams are of.
    media_id: String,
    /// The choice to resume the stream picked, over the streams.
    resume: Option<Resume>,
    message: &'static str,
    /// The streams to find by themselves, of a series' episode in progress (M11).
    find: Find,
}

impl DetailsState {
    /// The details of `poster`, and the query for them: TMDB's, or its add-on's meta. Writes
    /// `details: <title>` (the smoke test finds its title by it).
    pub fn new(poster: &Poster) -> (Self, Query) {
        log::info(&format!("details: {}", poster.title));
        let state = Self {
            kind: poster.kind,
            id: poster.tmdb_id,
            stremio: poster.stremio.clone(),
            title: poster.title.clone(),
            info: None,
            season: 0,
            in_episodes: false,
            episodes: None,
            episode: 0,
            streams: None,
            media_id: String::new(),
            resume: None,
            message: "",
            find: Find::Nothing,
        };
        let query = match poster.stremio {
            Some(_) => Query::Meta(poster.clone()),
            None => Query::Details {
                kind: poster.kind,
                id: poster.tmdb_id,
            },
        };
        (state, query)
    }

    /// Takes the details when they are this title's; the query for the first season's
    /// episodes of a TMDB series (a Stremio series' come with its details), or for the
    /// streams to find (M11).
    pub fn take_details(&mut self, info: TitleDetails) -> Option<Query> {
        let poster = &info.poster;
        if (poster.tmdb_id, poster.kind) != (self.id, self.kind) || poster.stremio != self.stremio {
            return None;
        }
        self.info = Some(info);
        self.focus_found_season();
        self.season_query().or_else(|| self.found_query())
    }

    /// Takes the episodes of season `number` of series `id` when they are the focused
    /// season's; the query for the streams to find (M11).
    pub fn take_season(
        &mut self,
        id: u64,
        number: u32,
        episodes: Vec<EpisodeInfo>,
    ) -> Option<Query> {
        if id == self.id && Some(number) == self.season_number() {
            self.episodes = Some((number, episodes));
            return self.found_query();
        }
        None
    }

    /// Takes the streams found for `id` when they are the ones asked; with none, says
    /// `No streams found`.
    pub fn take_streams(&mut self, id: &str, found: Vec<StreamChoice>) {
        let Some((asked, list @ None)) = &mut self.streams else {
            return;
        };
        if asked != id {
            return;
        }
        if found.is_empty() {
            self.streams = None;
            self.message = NO_STREAMS;
        } else {
            *list = Some(StreamList::new(found));
            self.message = "";
        }
    }

    /// Offers to resume `play` at `at` seconds, or to start it over.
    pub fn offer_resume(&mut self, play: Play, at: f64) {
        self.resume = Some(Resume::new(play, at));
    }

    /// Shows `message` (why the details or episodes did not come).
    pub fn set_message(&mut self, message: &'static str) {
        self.message = message;
    }

    /// What `action` does: on the streams, Up/Down move, Left/Right change the filter
    /// (D-488), OK plays the focused one and Back returns to the details;
    /// otherwise Back closes; on a movie OK asks its streams; on a series Up/Down move in
    /// the seasons (asking the season's episodes) or the episodes, Right/OK go to the
    /// episodes, Left back to the seasons, OK on an episode asks its streams.
    pub fn act(&mut self, action: Action) -> Outcome {
        if let Some(resume) = &mut self.resume {
            let outcome = resume.act(action);
            self.resume = self.resume.take().filter(|_| outcome.is_some());
            return outcome.unwrap_or(Outcome::Stay);
        }
        if let Some((_, list)) = &mut self.streams {
            match action {
                Action::Back => {
                    self.streams = None;
                    self.message = "";
                }
                Action::Ok => {
                    let stream = list.as_ref().and_then(StreamList::focused);
                    if let Some(source) = stream.and_then(|stream| stream.source.clone()) {
                        let title = self.title.clone();
                        let item = TestItem { title, source };
                        let watch = self.watch();
                        let start = None;
                        return Outcome::Pick(Play { item, watch, start });
                    }
                }
                _ => list.iter_mut().for_each(|list| list.act(action)),
            }
            return Outcome::Stay;
        }
        if action == Action::Back {
            return Outcome::Close;
        }
        if self.kind == MediaKind::Movie {
            let id = self.info.as_ref().and_then(|info| info.stream_id.clone());
            return if action == Action::Ok {
                self.ask_streams(id.map(|id| (movie_id(&id), id)))
            } else {
                Outcome::Stay
            };
        }
        match (action, self.in_episodes) {
            (Action::Up | Action::Down, false) => return self.step_season(by(action)),
            (Action::Up | Action::Down, true) => {
                self.episode = step(self.episode, by(action), self.episode_count());
            }
            (Action::Right | Action::Ok, false) => self.in_episodes = self.episode_count() > 0,
            (Action::Left, true) => self.in_episodes = false,
            (Action::Ok, true) => return self.ask_streams(self.episode_ids()),
            _ => {}
        }
        Outcome::Stay
    }

    /// The streams' columns (name lines, title lines; D-488), or the choice to resume (its
    /// lines as names), the focused one and the first on screen; `None` unless the streams
    /// came.
    pub fn streams(&self) -> Option<(Vec<Columns>, usize, usize)> {
        if let Some(resume) = &self.resume {
            let (lines, at, top) = resume.lines();
            let rows = lines.into_iter().map(|line| (line, String::new()));
            return Some((rows.collect(), at, top));
        }
        let (_, Some(list)) = self.streams.as_ref()? else {
            return None;
        };
        let top = (list.at() + 1).saturating_sub(STREAM_ROWS);
        Some((list.shown().map(stream_columns).collect(), list.at(), top))
    }

    /// The stream list's filter (D-488), e.g. `‹ All ›`; empty unless the streams show.
    pub fn stream_filter(&self) -> String {
        match (&self.resume, &self.streams) {
            (None, Some((_, Some(list)))) => list.filter(),
            _ => String::new(),
        }
    }

    /// Movie or series.
    pub fn kind(&self) -> MediaKind {
        self.kind
    }

    /// The title.
    pub fn title(&self) -> &str {
        &self.title
    }

    /// The details, once they came.
    pub fn info(&self) -> Option<&TitleDetails> {
        self.info.as_ref()
    }

    /// The focused season (index), its first line on screen, and whether the focus is on
    /// the episodes.
    pub fn seasons_focus(&self) -> (usize, usize, bool) {
        (self.season, top(self.season), self.in_episodes)
    }

    /// The focused season's episodes, the focused one and the first line on screen.
    pub fn episodes(&self) -> (&[EpisodeInfo], usize, usize) {
        let episodes = self.episodes.as_ref().map_or(&[][..], |(_, list)| list);
        (episodes, self.episode, top(self.episode))
    }

    /// The message to show, or empty.
    pub fn message(&self) -> &'static str {
        self.message
    }

    /// Asks the streams of `id` for the movie or episode `media_id`, or says `No streams
    /// found` without them.
    fn ask_streams(&mut self, ids: Option<(String, String)>) -> Outcome {
        let Some((media_id, id)) = ids else {
            self.message = NO_STREAMS;
            return Outcome::Stay;
        };
        self.media_id = media_id;
        self.streams = Some((id.clone(), None));
        self.message = FINDING;
        Outcome::Ask(Query::Streams {
            kind: self.kind,
            id,
        })
    }

    /// The focused episode's media id, and its id for the add-ons: its own (Stremio), else
    /// the series' IMDB id with the season and the episode, e.g. `tt0944947:1:1`.
    fn episode_ids(&self) -> Option<(String, String)> {
        let (season, episodes) = self.episodes.as_ref()?;
        let episode = episodes.get(self.episode)?;
        let series = self.info.as_ref()?.stream_id.as_deref()?;
        let id =
            (episode.id.clone()).unwrap_or_else(|| format!("{series}:{season}:{}", episode.number));
        Some((episode_id(series, *season, episode.number), id))
    }

    /// The movie or the episode whose streams are listed, as Continue watching shows it.
    fn watch(&self) -> Watch {
        let poster = self.info.as_ref().map(|info| &info.poster);
        Watch {
            media_id: self.media_id.clone(),
            kind: self.kind,
            title: self.title.clone(),
            poster_url: poster.and_then(|poster| poster.poster_url.clone()),
            tmdb_id: self.id,
        }
    }

    /// Moves the season focus by `by` and asks its episodes when it changed.
    fn step_season(&mut self, by: isize) -> Outcome {
        let count = self.info.as_ref().map_or(0, |info| info.seasons.len());
        let season = step(self.season, by, count);
        if season == self.season {
            return Outcome::Stay;
        }
        self.season = season;
        self.episodes = None;
        self.episode = 0;
        self.season_query().map_or(Outcome::Stay, Outcome::Ask)
    }

    /// The query for the focused season's episodes; for a Stremio series, its episodes
    /// from the details instead.
    fn season_query(&mut self) -> Option<Query> {
        let number = self.season_number()?;
        if self.stremio.is_none() {
            return Some(Query::Season {
                id: self.id,
                number,
            });
        }
        let all = self.info.iter().flat_map(|info| info.episodes.iter());
        let episodes = (all.filter(|(season, _)| *season == number))
            .map(|(_, episode)| episode.clone())
            .collect();
        self.episodes = Some((number, episodes));
        None
    }

    /// The focused season's number.
    fn season_number(&self) -> Option<u32> {
        let info = self.info.as_ref()?;
        info.seasons.get(self.season).map(|season| season.number)
    }

    /// How many episodes the focused season has here.
    fn episode_count(&self) -> usize {
        self.episodes().0.len()
    }
}

/// −1 for Up, +1 otherwise.
fn by(action: Action) -> isize {
    if action == Action::Up { -1 } else { 1 }
}

/// `at` moved by `by` within `0..len`, stopping at the ends.
fn step(at: usize, by: isize, len: usize) -> usize {
    at.saturating_add_signed(by).min(len.saturating_sub(1))
}

/// The first line on screen for the focused line `at`.
fn top(at: usize) -> usize {
    (at + 1).saturating_sub(LINES)
}

#[cfg(test)]
mod stream_tests;
#[cfg(test)]
mod tests;
