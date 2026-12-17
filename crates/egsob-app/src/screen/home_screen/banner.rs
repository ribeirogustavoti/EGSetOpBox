// SPDX-License-Identifier: GPL-3.0-only
//! Home's banner (M11): the latest title of Continue watching, else TMDB's first popular
//! movie. Pure state, tested without a window.

use egsob_core::{CONTINUE_WATCHING, HomeRow, MediaKind, Poster};

/// The banner's title.
#[derive(Debug, Clone, PartialEq)]
pub struct Banner {
    poster: Poster,
}

impl Banner {
    /// The banner of `rows` (the feed's, Continue watching first); `None` without a title
    /// for it.
    pub fn choose(rows: &[HomeRow]) -> Option<Self> {
        let poster = match rows.first() {
            Some(row) if row.title == CONTINUE_WATCHING => row.posters.first()?,
            _ => popular_movie(rows)?,
        };
        Some(Self {
            poster: poster.clone(),
        })
    }

    /// The title.
    pub fn poster(&self) -> &Poster {
        &self.poster
    }
}

/// TMDB's first popular movie in `rows`.
fn popular_movie(rows: &[HomeRow]) -> Option<&Poster> {
    (rows.iter().flat_map(|row| row.posters.iter()))
        .find(|poster| poster.kind == MediaKind::Movie && poster.tmdb_id != 0)
}

#[cfg(test)]
mod tests;
