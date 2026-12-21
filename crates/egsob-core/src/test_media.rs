// SPDX-License-Identifier: GPL-3.0-only
//! What the player plays: a title and where its stream comes from.

use crate::live::AddonScript;
use crate::torrent::TorrentSource;
use crate::widevine::WidevineStream;

/// Where an item's stream comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TestSource {
    /// A file path, or an HTTP or HLS URL, given to the player as it is.
    Url(String),
    /// The live stream of a video channel, by its handle (e.g. `@euronewspt`), resolved each time
    /// it plays.
    YouTube(String),
    /// An add-on channel whose script gives the stream each time it plays (D-287).
    Script(AddonScript),
    /// An add-on channel protected by Widevine (D-354), opened each time it plays.
    Widevine(WidevineStream),
    /// A video, by id (a Stremio stream's `ytId`, D-334), resolved each time it plays.
    Video(String),
    /// A torrent (a Stremio stream's `infoHash`, D-420), opened each time it plays.
    Torrent(TorrentSource),
}

impl TestSource {
    /// Whether the source plays through Google's Widevine module.
    #[must_use]
    pub fn uses_widevine(&self) -> bool {
        match self {
            Self::Widevine(_) => true,
            Self::Script(script) => script.widevine,
            _ => false,
        }
    }
}

/// One thing to play: a channel, a movie or an episode.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestItem {
    /// Title shown on screen.
    pub title: String,
    /// What the player plays.
    pub source: TestSource,
}
