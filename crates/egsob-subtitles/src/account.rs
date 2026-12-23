// SPDX-License-Identifier: GPL-3.0-only
//! The user's side of `OpenSubtitles` (Chat Master D-40): logging in.

use serde::Deserialize;

use crate::SubtitlesError;
use crate::opensubtitles::{OPENSUBTITLES_API, OpenSubtitles, json};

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
}

#[derive(Deserialize)]
struct RawLogin {
    token: String,
    #[serde(default)]
    base_url: String,
}
