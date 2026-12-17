// SPDX-License-Identifier: GPL-3.0-only
//! Home's banner (M11): the latest title of Continue watching, else TMDB's first popular
//! movie, with its details once they come. Pure state, tested without a window.

use egsob_core::{CONTINUE_WATCHING, HomeRow, Left, MediaKind, Poster, Query, TitleDetails};

/// The banner's title, the episode in progress of a series, and its details.
#[derive(Debug, Clone, PartialEq)]
pub struct Banner {
    poster: Poster,
    episode: Option<(u32, u32)>,
    info: Option<TitleDetails>,
}

impl Banner {
    /// The banner of `rows` (the feed's, Continue watching first, with `left` its titles'
    /// positions), and the query for its details; `None` without a title for it.
    pub fn choose(rows: &[HomeRow], left: &[Option<Left>]) -> Option<(Self, Query)> {
        let (poster, episode) = match rows.first() {
            Some(row) if row.title == CONTINUE_WATCHING => {
                let left = left.first().copied().flatten();
                (
                    row.posters.first()?.clone(),
                    left.and_then(|left| left.episode),
                )
            }
            _ => (popular_movie(rows)?.clone(), None),
        };
        let query = match poster.stremio {
            Some(_) => Query::Meta(poster.clone()),
            None => Query::Details {
                kind: poster.kind,
                id: poster.tmdb_id,
            },
        };
        let banner = Self {
            poster,
            episode,
            info: None,
        };
        Some((banner, query))
    }

    /// Whether this banner shows the title of `other` already.
    pub fn shows(&self, other: &Self) -> bool {
        same(&self.poster, &other.poster)
    }

    /// Takes the details when they are the banner's title's.
    pub fn take_details(&mut self, info: &TitleDetails) {
        if same(&info.poster, &self.poster) {
            self.info = Some(info.clone());
        }
    }

    /// The title.
    pub fn poster(&self) -> &Poster {
        &self.poster
    }

    /// A series' episode in progress: its season and its number.
    pub fn episode(&self) -> Option<(u32, u32)> {
        self.episode
    }

    /// The details, once they came.
    pub fn info(&self) -> Option<&TitleDetails> {
        self.info.as_ref()
    }
}

/// Whether `a` and `b` are the same title: kind, TMDB id and Stremio id.
fn same(a: &Poster, b: &Poster) -> bool {
    (a.kind, a.tmdb_id, &a.stremio) == (b.kind, b.tmdb_id, &b.stremio)
}

/// TMDB's first popular movie in `rows`.
fn popular_movie(rows: &[HomeRow]) -> Option<&Poster> {
    (rows.iter().flat_map(|row| row.posters.iter()))
        .find(|poster| poster.kind == MediaKind::Movie && poster.tmdb_id != 0)
}

#[cfg(test)]
mod tests;
