// SPDX-License-Identifier: GPL-3.0-only
//! The details' lines (Chat Master D-342, D-345): the facts line, an episode's line and a
//! stream's two columns (D-488).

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

/// A stream's name lines and title lines (D-488).
pub type Columns = (String, String);

/// Most lines a stream's column shows (D-488).
pub const COLUMN_LINES: usize = 3;

/// A stream's two columns (D-488): its name lines and its title lines as core gives them,
/// e.g. `Torrentio\n4k` and `Big.Buck.Bunny.mkv\n52 14 GB`.
pub fn stream_columns(stream: &StreamChoice) -> Columns {
    (column(&stream.name), column(&stream.title))
}

/// The first [`COLUMN_LINES`] lines of `text`, the last ending with ` …` when more were cut.
fn column(text: &str) -> String {
    let mut kept = (text.lines().take(COLUMN_LINES))
        .collect::<Vec<_>>()
        .join("\n");
    if text.lines().count() > COLUMN_LINES {
        kept.push_str(" …");
    }
    kept
}
