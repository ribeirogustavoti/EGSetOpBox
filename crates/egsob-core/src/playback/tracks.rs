// SPDX-License-Identifier: GPL-3.0-only
//! The playing item's audio and subtitle tracks: listed, chosen, and a subtitle file added
//! (Chat Master D-166, D-175).

use std::path::Path;

use egsob_player::TrackKind as PlayerKind;

use super::Playback;
use crate::error::CoreError;

/// Kind of a track.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrackKind {
    /// Sound.
    Audio,
    /// Subtitles.
    Subtitle,
}

/// One audio or subtitle track of the playing item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Track {
    /// The player's id of the track.
    pub id: i64,
    /// Audio or subtitles.
    pub kind: TrackKind,
    /// Its language tag, e.g. `por` or `pt-BR`, when it has one.
    pub language: Option<String>,
    /// Its title, when it has one.
    pub title: Option<String>,
    /// Whether it plays now.
    pub selected: bool,
}

impl Playback {
    /// The audio and subtitle tracks of the playing item; empty when nothing plays.
    ///
    /// # Errors
    ///
    /// When libmpv cannot read them.
    pub fn tracks(self) -> Result<Vec<Track>, CoreError> {
        let tracks = self.player.tracks().map_err(CoreError::service)?;
        Ok(tracks
            .into_iter()
            .map(|track| Track {
                id: track.id,
                kind: match track.kind {
                    PlayerKind::Audio => TrackKind::Audio,
                    PlayerKind::Subtitle => TrackKind::Subtitle,
                },
                language: track.language,
                title: track.title,
                selected: track.selected,
            })
            .collect())
    }

    /// Plays track `id` of `kind`, or no track of that kind with `None`: subtitles off.
    ///
    /// # Errors
    ///
    /// When the track is not one of the item's, or libmpv rejects it.
    pub fn select_track(self, kind: TrackKind, id: Option<i64>) -> Result<(), CoreError> {
        let kind = match kind {
            TrackKind::Audio => PlayerKind::Audio,
            TrackKind::Subtitle => PlayerKind::Subtitle,
        };
        (self.player.select_track(kind, id)).map_err(CoreError::service)
    }

    /// Adds the subtitle file at `path` as a track named `title` in `language`, and shows
    /// it.
    ///
    /// # Errors
    ///
    /// When the file cannot be opened, or libmpv rejects it.
    pub fn add_subtitle(self, path: &Path, title: &str, language: &str) -> Result<(), CoreError> {
        let path = path.to_string_lossy();
        (self.player.add_subtitle(&path, title, language)).map_err(CoreError::service)
    }
}
