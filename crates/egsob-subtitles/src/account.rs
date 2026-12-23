// SPDX-License-Identifier: GPL-3.0-only
//! The user's side of `OpenSubtitles` (Chat Master D-40): logging in, and downloading a
//! subtitle file within the daily quota.

use std::time::Duration;

use serde::Deserialize;

use crate::SubtitlesError;
use crate::opensubtitles::{OPENSUBTITLES_API, OpenSubtitles, json};

/// The most of a subtitle file that is read: 2 MiB.
const MAX_FILE: u64 = 2 * 1024 * 1024;

/// What a download gave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Download {
    /// The subtitle file's text (UTF-8, as the API sends it).
    File(String),
    /// The day's downloads are used up; when they come back, as the API says it (a UTC
    /// time), or its message.
    Limit(String),
}

impl OpenSubtitles {
    /// Logs `username` in with `password`, so that downloads count on that user's quota;
    /// later requests go to the host the API names.
    ///
    /// # Errors
    ///
    /// [`SubtitlesError::Http`] when the login is refused or fails (never with the
    /// password), [`SubtitlesError::Json`] when the answer is not the one expected.
    pub fn login(&mut self, username: &str, password: &str) -> Result<(), SubtitlesError> {
        let body = serde_json::json!({ "username": username, "password": password });
        let (status, text) = self.send("login", Some(&body.to_string()))?;
        if !(200..300).contains(&status) {
            return Err(SubtitlesError::http("login", format!("status {status}")));
        }
        let answer: RawLogin = json("login", &text)?;
        if self.base == OPENSUBTITLES_API && !answer.base_url.is_empty() {
            self.base = format!("https://{}/api/v1", answer.base_url);
        }
        self.token = Some(answer.token);
        Ok(())
    }

    /// Downloads file `file_id` of a search: its text, or [`Download::Limit`] when the day's
    /// downloads are used up (status 406, or none remaining before this one).
    ///
    /// # Errors
    ///
    /// [`SubtitlesError::Http`] when the API or the file cannot be reached,
    /// [`SubtitlesError::Json`] when the answer is not the one expected.
    pub fn download(&self, file_id: u64) -> Result<Download, SubtitlesError> {
        let body = serde_json::json!({ "file_id": file_id }).to_string();
        let (status, text) = self.send("download", Some(&body))?;
        let answer: Option<RawDownload> = serde_json::from_str(&text).ok();
        let limit = |answer: Option<&RawDownload>| {
            let answer = answer.filter(|a| !a.reset_time_utc.is_empty() || !a.message.is_empty());
            Download::Limit(answer.map_or_else(String::new, RawDownload::when))
        };
        match (status, &answer) {
            (406, _) => Ok(limit(answer.as_ref())),
            (200..=299, Some(answer)) if !answer.link.is_empty() => self.file(&answer.link),
            (200..=299, Some(answer)) if answer.remaining < 0 => Ok(limit(Some(answer))),
            (200..=299, _) => json::<RawDownload>("download", &text).map(|_| limit(None)),
            (status, _) => Err(SubtitlesError::http("download", format!("status {status}"))),
        }
    }

    /// The text of the file at `link`.
    fn file(&self, link: &str) -> Result<Download, SubtitlesError> {
        let http = |error: ureq::Error| SubtitlesError::http("subtitle file", error.to_string());
        let mut response = (self.agent.get(link))
            .config()
            .timeout_global(Some(Duration::from_secs(30)))
            .build()
            .call()
            .map_err(http)?;
        let status = response.status().as_u16();
        if !(200..300).contains(&status) {
            return Err(SubtitlesError::http(
                "subtitle file",
                format!("status {status}"),
            ));
        }
        let text = (response.body_mut().with_config())
            .limit(MAX_FILE)
            .read_to_string()
            .map_err(http)?;
        Ok(Download::File(text))
    }
}

#[derive(Deserialize)]
struct RawLogin {
    token: String,
    #[serde(default)]
    base_url: String,
}

#[derive(Deserialize)]
struct RawDownload {
    #[serde(default)]
    link: String,
    #[serde(default)]
    remaining: i64,
    #[serde(default)]
    message: String,
    #[serde(default)]
    reset_time_utc: String,
}

impl RawDownload {
    /// When the quota comes back: its UTC time, else the API's message.
    fn when(&self) -> String {
        if self.reset_time_utc.is_empty() {
            self.message.clone()
        } else {
            self.reset_time_utc.clone()
        }
    }
}
