// SPDX-License-Identifier: GPL-3.0-only
//! The HTTP headers sent with one stream (Chat Master D-465): mpv's own `User-Agent` is
//! refused by some services, so an add-on may name another, and a `Referer`. They are
//! `loadfile` options, so they hold for that item only.

use crate::error::PlayerError;
use crate::player::Player;

/// Headers for one stream; `None` keeps mpv's own.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StreamHeaders {
    /// The `User-Agent` header.
    pub user_agent: Option<String>,
    /// The `Referer` header.
    pub referer: Option<String>,
}

impl Player {
    /// Like [`Player::load_with_audio`], sending `headers` with the stream.
    ///
    /// # Errors
    ///
    /// [`PlayerError::Command`] when libmpv rejects a command.
    pub fn load_with_headers(
        &self,
        url: &str,
        audio: Option<&str>,
        headers: &StreamHeaders,
    ) -> Result<(), PlayerError> {
        let options = file_options(headers);
        if options.is_empty() {
            return self.load_with_audio(url, audio);
        }
        self.set_audio_files(audio)?;
        self.command("loadfile", &[url, "replace", "-1", &options])
    }
}

/// `loadfile`'s options for `headers`, each value in mpv's `%<bytes>%` form so that a comma
/// in it (`KHTML, like Gecko`) does not end it; empty when there are none.
#[must_use]
pub fn file_options(headers: &StreamHeaders) -> String {
    let named = [
        ("user-agent", headers.user_agent.as_deref()),
        ("referrer", headers.referer.as_deref()),
    ];
    let options = named
        .iter()
        .filter_map(|(name, value)| value.map(|value| format!("{name}=%{}%{value}", value.len())));
    options.collect::<Vec<_>>().join(",")
}
