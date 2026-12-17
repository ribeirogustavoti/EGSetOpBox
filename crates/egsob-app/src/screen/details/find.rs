// SPDX-License-Identifier: GPL-3.0-only
//! The details opened by the banner's `Play` (M11): once the details come, a movie's
//! streams are asked; a series' focus goes to the episode in progress (else its first
//! season's first episode), whose streams are asked once the season's episodes came.

use egsob_core::{MediaKind, Query, movie_id};

use super::{DetailsState, Outcome};

/// The streams to find by themselves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Find {
    /// None: the details were opened another way.
    Nothing,
    /// A movie's, or a series' first episode's.
    First,
    /// Episode `.1` of season `.0`.
    Episode(u32, u32),
}

impl DetailsState {
    /// Finds the streams by itself once the details come: a movie's, or a series' episode
    /// `episode` (its season and its number), else its first.
    pub fn find_streams(&mut self, episode: Option<(u32, u32)>) {
        self.find = episode.map_or(Find::First, |(season, number)| {
            Find::Episode(season, number)
        });
    }

    /// Focuses the season of the episode to find, when there is one.
    pub(super) fn focus_found_season(&mut self) {
        let Find::Episode(number, _) = self.find else {
            return;
        };
        let mut seasons = self.info.iter().flat_map(|info| info.seasons.iter());
        if let Some(at) = seasons.position(|season| season.number == number) {
            self.season = at;
        }
    }

    /// The query for the streams to find, once what they need came: a movie's details, or
    /// a series' episodes.
    pub(super) fn found_query(&mut self) -> Option<Query> {
        let episode = match self.find {
            Find::Nothing => return None,
            Find::First => None,
            Find::Episode(season, number) => Some((season, number)),
        };
        let stream_id = self.info.as_ref()?.stream_id.clone();
        let outcome = if self.kind == MediaKind::Movie {
            self.find = Find::Nothing;
            self.ask_streams(stream_id.map(|id| (movie_id(&id), id)))
        } else {
            let (season, episodes) = self.episodes.as_ref()?;
            let wanted = episode.filter(|(number, _)| number == season);
            self.episode = (wanted.and_then(|(_, number)| {
                (episodes.iter()).position(|found| found.number == number)
            }))
            .unwrap_or_default();
            self.find = Find::Nothing;
            self.in_episodes = !episodes.is_empty();
            self.ask_streams(self.episode_ids())
        };
        match outcome {
            Outcome::Ask(query) => Some(query),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests;
