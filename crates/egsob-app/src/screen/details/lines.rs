// SPDX-License-Identifier: GPL-3.0-only
//! The details' lines (Chat Master D-342, D-345): the facts line, an episode's line and a
//! stream's line.

use egsob_core::{EpisodeInfo, MediaKind, StreamChoice, TitleDetails};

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

/// A stream's line, e.g. `Torrentio · 1080p · Big Buck Bunny`; a torrent's says it needs
/// the torrent engine (M7).
pub fn stream_line(stream: &StreamChoice) -> String {
    let parts = match stream.source {
        Some(_) => vec![
            stream.addon.as_str(),
            stream.name.as_str(),
            stream.title.as_str(),
        ],
        None => vec![
            stream.addon.as_str(),
            "Torrent – needs the torrent engine (M7)",
        ],
    };
    (parts.iter())
        .map(|part| part.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" · ")
}
