// SPDX-License-Identifier: GPL-3.0-only
//! Home's banner (M11): the latest title of Continue watching, else TMDB's first popular
//! movie, with its details once they come. Pure state, tested without a window.

use egsob_core::{CONTINUE_WATCHING, HomeRow, MediaKind, Poster, Query, TitleDetails};

/// The banner's title and its details.
#[derive(Debug, Clone, PartialEq)]
pub struct Banner {
    poster: Poster,
    info: Option<TitleDetails>,
}

impl Banner {
    /// The banner of `rows` (the feed's, Continue watching first), and the query for its
    /// details; `None` without a title for it.
    pub fn choose(rows: &[HomeRow]) -> Option<(Self, Query)> {
        let poster = match rows.first() {
            Some(row) if row.title == CONTINUE_WATCHING => row.posters.first()?.clone(),
            _ => popular_movie(rows)?.clone(),
        };
        let query = match poster.stremio {
            Some(_) => Query::Meta(poster.clone()),
            None => Query::Details {
                kind: poster.kind,
                id: poster.tmdb_id,
            },
        };
        let banner = Self { poster, info: None };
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
