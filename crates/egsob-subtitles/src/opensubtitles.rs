// SPDX-License-Identifier: GPL-3.0-only
//! `OpenSubtitles`' REST API (Chat Master D-40): subtitles found for a movie or an episode
//! by its IMDB id, in the box's languages.

use std::time::Duration;

use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::SubtitlesError;

/// The API's address.
pub const OPENSUBTITLES_API: &str = "https://api.opensubtitles.com/api/v1";

/// How long a request may take.
const TIMEOUT: Duration = Duration::from_secs(10);

/// The most of an answer that is read: 4 MiB.
const MAX_ANSWER: u64 = 4 * 1024 * 1024;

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

/// The `OpenSubtitles` API with the box's key.
pub struct OpenSubtitles {
    pub(crate) base: String,
    key: String,
    /// The user's token once logged in.
    pub(crate) token: Option<String>,
    pub(crate) agent: ureq::Agent,
}

impl OpenSubtitles {
    /// The API at `base` (normally [`OPENSUBTITLES_API`]) with API key `key`, telling it
    /// `user_agent` (e.g. `EGSetOpBox v0.11.0`).
    #[must_use]
    pub fn new(base: &str, key: &str, user_agent: &str) -> Self {
        let agent = ureq::Agent::config_builder()
            .timeout_global(Some(TIMEOUT))
            .user_agent(user_agent)
            .http_status_as_error(false)
            .build()
            .into();
        Self {
            base: base.trim_end_matches('/').to_owned(),
            key: key.to_owned(),
            token: None,
            agent,
        }
    }

    /// The subtitle files of `query` in `languages` (e.g. `pt-br`, `en`), most downloaded
    /// first; machine-translated ones are left out by the API.
    ///
    /// # Errors
    ///
    /// [`SubtitlesError::Http`] when the API cannot be asked, [`SubtitlesError::Json`] when
    /// its answer is not the one expected.
    pub fn search(&self, query: &Query, languages: &[&str]) -> Result<Vec<Found>, SubtitlesError> {
        search_answer(&self.get(&search_path(query, languages))?)
    }

    /// The text answer of `path` under the base.
    fn get(&self, path: &str) -> Result<String, SubtitlesError> {
        let what = path.split('?').next().unwrap_or(path);
        match self.send(path, None)? {
            (200..=299, text) => Ok(text),
            (status, _) => Err(SubtitlesError::http(what, format!("status {status}"))),
        }
    }

    /// Sends `path` under the base, a GET or a POST of the JSON `body`, with the key and the
    /// user's token; the status and the answer's text, whatever the status.
    pub(crate) fn send(
        &self,
        path: &str,
        body: Option<&str>,
    ) -> Result<(u16, String), SubtitlesError> {
        let what = path.split('?').next().unwrap_or(path);
        let http = |error: ureq::Error| SubtitlesError::http(what, error.to_string());
        let url = format!("{}/{path}", self.base);
        let bearer = self.token.as_ref().map(|token| format!("Bearer {token}"));
        let mut response = match body {
            None => with_auth(self.agent.get(url), &self.key, bearer.as_deref()).call(),
            Some(body) => with_auth(self.agent.post(url), &self.key, bearer.as_deref())
                .header("Content-Type", "application/json")
                .send(body),
        }
        .map_err(http)?;
        let text = (response.body_mut().with_config())
            .limit(MAX_ANSWER)
            .read_to_string()
            .map_err(http)?;
        Ok((response.status().as_u16(), text))
    }
}

/// `request` with the key, the user's `bearer` token if any, and JSON accepted.
fn with_auth<B>(
    request: ureq::RequestBuilder<B>,
    key: &str,
    bearer: Option<&str>,
) -> ureq::RequestBuilder<B> {
    let request = (request.header("Api-Key", key)).header("Accept", "application/json");
    match bearer {
        Some(bearer) => request.header("Authorization", bearer),
        None => request,
    }
}

/// `text` read as the JSON answer to `what`.
pub(crate) fn json<T: DeserializeOwned>(what: &str, text: &str) -> Result<T, SubtitlesError> {
    serde_json::from_str(text).map_err(|error| SubtitlesError::Json {
        what: what.to_owned(),
        message: error.to_string(),
    })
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
    let answer: RawSearch = json("subtitles", text)?;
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
