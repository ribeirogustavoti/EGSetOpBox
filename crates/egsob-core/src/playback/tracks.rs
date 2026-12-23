// SPDX-License-Identifier: GPL-3.0-only
//! The playing item's audio and subtitle tracks: listed, chosen, and a subtitle file added
//! (Chat Master D-166, D-175), and the subtitles' size.

use std::path::Path;

use egsob_player::TrackKind as PlayerKind;

use super::Playback;
use crate::error::CoreError;

/// The setting's name in the store for the subtitles' size.
pub const SUBTITLE_SIZE_SETTING: &str = "subtitles.size";

/// How big subtitles are drawn on the TV.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SubtitleSize {
    /// About 40 pixels high at 1080p.
    Small,
    /// About 48 pixels high at 1080p.
    #[default]
    Medium,
    /// About 60 pixels high at 1080p.
    Large,
}

impl SubtitleSize {
    /// The sizes, smallest first.
    const ALL: [Self; 3] = [Self::Small, Self::Medium, Self::Large];

    /// The size stored as `value` (`small`, `medium` or `large`); Medium for anything else.
    #[must_use]
    pub fn from_setting(value: Option<&str>) -> Self {
        (Self::ALL.into_iter())
            .find(|size| Some(size.setting()) == value)
            .unwrap_or_default()
    }

    /// The value stored for it.
    #[must_use]
    pub fn setting(self) -> &'static str {
        match self {
            Self::Small => "small",
            Self::Medium => "medium",
            Self::Large => "large",
        }
    }

    /// Its name on screen.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Small => "Small",
            Self::Medium => "Medium",
            Self::Large => "Large",
        }
    }

    /// The next size, or the one before with `back`, staying at the ends.
    #[must_use]
    pub fn step(self, back: bool) -> Self {
        let at = Self::ALL.iter().position(|size| *size == self).unwrap_or(1);
        let to = if back {
            at.saturating_sub(1)
        } else {
            (at + 1).min(2)
        };
        Self::ALL[to]
    }

    /// mpv's font size for it, measured on a window 720 pixels high.
    fn scaled(self) -> u32 {
        match self {
            Self::Small => 27,
            Self::Medium => 32,
            Self::Large => 40,
        }
    }
}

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

    /// Draws subtitles at `size` from now on.
    ///
    /// # Errors
    ///
    /// When libmpv rejects the size.
    pub fn set_subtitle_size(self, size: SubtitleSize) -> Result<(), CoreError> {
        (self.player.set_subtitle_size(size.scaled())).map_err(CoreError::service)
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
