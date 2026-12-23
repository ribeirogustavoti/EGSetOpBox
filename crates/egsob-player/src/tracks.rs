// SPDX-License-Identifier: GPL-3.0-only
//! Read-only list of the audio and subtitle tracks.

use libmpv2::{GetData, Mpv};

use crate::error::PlayerError;

/// Kind of a listed track.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrackKind {
    /// An audio track (mpv type `audio`).
    Audio,
    /// A subtitle track (mpv type `sub`).
    Subtitle,
}

/// One audio or subtitle track of the current item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Track {
    /// mpv track id.
    pub id: i64,
    /// Audio or subtitle.
    pub kind: TrackKind,
    /// Language tag, e.g. `por` or `eng`, when the media has one.
    pub language: Option<String>,
    /// Track title, when the media has one.
    pub title: Option<String>,
    /// Whether mpv currently plays this track.
    pub selected: bool,
}

/// Reads mpv's `track-list`, skipping video tracks.
pub(crate) fn read(mpv: &Mpv) -> Result<Vec<Track>, PlayerError> {
    let count: i64 = property(mpv, "track-list/count")?;
    let mut tracks = Vec::new();
    for index in 0..count {
        let prefix = format!("track-list/{index}");
        let kind = match property::<String>(mpv, &format!("{prefix}/type"))?.as_str() {
            "audio" => TrackKind::Audio,
            "sub" => TrackKind::Subtitle,
            _ => continue,
        };
        tracks.push(Track {
            id: property(mpv, &format!("{prefix}/id"))?,
            kind,
            language: mpv.get_property(&format!("{prefix}/lang")).ok(),
            title: mpv.get_property(&format!("{prefix}/title")).ok(),
            selected: property(mpv, &format!("{prefix}/selected"))?,
        });
    }
    Ok(tracks)
}

/// Plays track `id` of `kind`, or no track of that kind with `None` (mpv `aid` or `sid`).
pub(crate) fn select(mpv: &Mpv, kind: TrackKind, id: Option<i64>) -> Result<(), PlayerError> {
    let name = match kind {
        TrackKind::Audio => "aid",
        TrackKind::Subtitle => "sid",
    };
    let value = id.map_or_else(|| "no".to_owned(), |id| id.to_string());
    mpv.set_property(name, value)
        .map_err(|source| PlayerError::Property {
            name: name.to_owned(),
            source,
        })
}

/// Reads one mpv property, naming it in the error.
pub(crate) fn property<T: GetData>(mpv: &Mpv, name: &str) -> Result<T, PlayerError> {
    mpv.get_property(name)
        .map_err(|source| PlayerError::Property {
            name: name.to_owned(),
            source,
        })
}
