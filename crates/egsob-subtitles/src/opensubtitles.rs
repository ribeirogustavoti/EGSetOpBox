// SPDX-License-Identifier: GPL-3.0-only
//! `OpenSubtitles`' REST API (Chat Master D-40): subtitles found for a movie or an episode
//! by its IMDB id, in the box's languages.

use serde::Deserialize;

use crate::SubtitlesError;

/// The API's address.
pub const OPENSUBTITLES_API: &str = "https://api.opensubtitles.com/api/v1";

/// What is searched: a movie, or an episode of a series, by IMDB id (`tt` and leading zeros
/// left out, e.g. 1254207).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Query {
    /// The movie's or the series' IMDB number.
    pub imdb: u64,
    /// An episode's season and number.
    pub episode: Option<(u32, u32)>,
}

/// A subtitle file found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    /// Its id, asked for to download it.
    pub file_id: u64,
    /// Its language, e.g. `pt-BR` or `en`.
    pub language: String,
    /// The release it was made for.
    pub release: String,
    /// How many times it was downloaded.
    pub downloads: u64,
    /// Whether it describes sounds for the deaf.
    pub hearing_impaired: bool,
}

/// The search's path under the API's address for `query` in `languages` (e.g. `pt-BR`,
/// `en`): its parameters sorted by name and in lowercase, as the API asks, so that it
/// answers without a redirect.
#[must_use]
pub fn search_path(query: &Query, languages: &[&str]) -> String {
    let mut languages: Vec<String> = languages.iter().map(|l| l.to_lowercase()).collect();
    languages.sort();
    let languages = languages.join(",");
    match query.episode {
        None => format!("subtitles?imdb_id={}&languages={languages}", query.imdb),
        Some((season, episode)) => format!(
            "subtitles?episode_number={episode}&languages={languages}&parent_imdb_id={}&season_number={season}",
            query.imdb
        ),
    }
}

/// The files of a search's JSON answer `text`, most downloaded first.
///
/// # Errors
///
/// [`SubtitlesError::Json`] when `text` is not the answer expected.
pub fn search_answer(text: &str) -> Result<Vec<Found>, SubtitlesError> {
    let answer: RawSearch = serde_json::from_str(text).map_err(|error| SubtitlesError::Json {
        what: "subtitles".to_owned(),
        message: error.to_string(),
    })?;
    let mut found: Vec<Found> = (answer.data.into_iter())
        .flat_map(|item| {
            let a = item.attributes;
            (a.files.into_iter()).map(move |file| Found {
                file_id: file.file_id,
                language: a.language.clone(),
                release: a.release.clone(),
                downloads: a.download_count,
                hearing_impaired: a.hearing_impaired,
            })
        })
        .collect();
    found.sort_by_key(|found| std::cmp::Reverse(found.downloads));
    Ok(found)
}

/// The search's answer.
#[derive(Deserialize)]
struct RawSearch {
    #[serde(default)]
    data: Vec<RawItem>,
}

#[derive(Deserialize)]
struct RawItem {
    attributes: RawAttributes,
}

#[derive(Deserialize)]
struct RawAttributes {
    #[serde(default)]
    language: String,
    #[serde(default)]
    release: String,
    #[serde(default)]
    download_count: u64,
    #[serde(default)]
    hearing_impaired: bool,
    #[serde(default)]
    files: Vec<RawFile>,
}

#[derive(Deserialize)]
struct RawFile {
    file_id: u64,
}

#[cfg(test)]
mod tests;
