// SPDX-License-Identifier: GPL-3.0-only
//! A title's details and their focus (Chat Master D-330, D-342): a movie's `Play`, or a
//! series' seasons and the focused season's episodes; a Stremio add-on's title has its
//! details and episodes from the add-on's meta (D-345). Play comes with the stream list, so
//! until then OK on `Play` or an episode says `No streams found`. Pure state, tested
//! without a window.

use egsob_core::{Action, EpisodeInfo, MediaKind, Poster, Query, StremioTitle, TitleDetails};

/// Shown on OK on `Play` or an episode until wave 3 brings the streams (D-334, D-342).
pub const NO_STREAMS: &str = "No streams found";

/// Season or episode lines on screen.
pub const LINES: usize = 6;

/// What a key on the details asks of Home.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// Nothing more.
    Stay,
    /// Close the details (Back).
    Close,
    /// Ask the catalog.
    Ask(Query),
}

/// The details shown: the title, its details once they come, and the focus.
#[derive(Debug, Clone, PartialEq, Eq)]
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
    message: &'static str,
}

impl DetailsState {
    /// The details of `poster`, and the query for them: TMDB's, or its add-on's meta.
    pub fn new(poster: &Poster) -> (Self, Query) {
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
            message: "",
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
    /// episodes of a TMDB series (a Stremio series' come with its details).
    pub fn take_details(&mut self, info: TitleDetails) -> Option<Query> {
        let poster = &info.poster;
        if (poster.tmdb_id, poster.kind) != (self.id, self.kind) || poster.stremio != self.stremio {
            return None;
        }
        self.info = Some(info);
        self.season_query()
    }

    /// Takes the episodes of season `number` of series `id` when they are the focused
    /// season's.
    pub fn take_season(&mut self, id: u64, number: u32, episodes: Vec<EpisodeInfo>) {
        if id == self.id && Some(number) == self.season_number() {
            self.episodes = Some((number, episodes));
        }
    }

    /// Shows `message` (why the details or episodes did not come).
    pub fn set_message(&mut self, message: &'static str) {
        self.message = message;
    }

    /// What `action` does: Back closes; on a movie OK says `No streams found`; on a series
    /// Up/Down move in the seasons (asking the season's episodes) or the episodes,
    /// Right/OK go to the episodes, Left back to the seasons, OK on an episode says
    /// `No streams found`.
    pub fn act(&mut self, action: Action) -> Outcome {
        if action == Action::Back {
            return Outcome::Close;
        }
        if self.kind == MediaKind::Movie {
            if action == Action::Ok {
                self.message = NO_STREAMS;
            }
            return Outcome::Stay;
        }
        match (action, self.in_episodes) {
            (Action::Up | Action::Down, false) => return self.step_season(by(action)),
            (Action::Up | Action::Down, true) => {
                self.episode = step(self.episode, by(action), self.episode_count());
            }
            (Action::Right | Action::Ok, false) => self.in_episodes = self.episode_count() > 0,
            (Action::Left, true) => self.in_episodes = false,
            (Action::Ok, true) => self.message = NO_STREAMS,
            _ => {}
        }
        Outcome::Stay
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

/// The facts line (D-342): the year, a movie's runtime or a series' seasons (specials not
/// counted), and the genres, e.g. `2010 · 148 min · Action, Science Fiction`.
pub fn facts(kind: MediaKind, info: &TitleDetails) -> String {
    let length = match kind {
        MediaKind::Movie => info.runtime_minutes.map(|minutes| format!("{minutes} min")),
        MediaKind::Series => {
            let count = info
                .seasons
                .iter()
                .filter(|season| season.number > 0)
                .count();
            let unit = if count == 1 { "season" } else { "seasons" };
            Some(format!("{count} {unit}"))
        }
    };
    let genres = (!info.genres.is_empty()).then(|| info.genres.join(", "));
    [info.year.map(|year| year.to_string()), length, genres]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" · ")
}

/// An episode's line, e.g. `3  What Is Dead May Never Die · 53 min`.
pub fn episode_line(episode: &EpisodeInfo) -> String {
    match episode.runtime_minutes {
        Some(minutes) => format!("{}  {} · {minutes} min", episode.number, episode.name),
        None => format!("{}  {}", episode.number, episode.name),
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
mod tests;
