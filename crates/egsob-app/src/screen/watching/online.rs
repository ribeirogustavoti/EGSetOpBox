// SPDX-License-Identifier: GPL-3.0-only
//! The subtitles found online for the title watched (Chat Master D-40): searched once, the
//! first time its subtitles' list opens, and one fetched at a time; a fetched file is added
//! and shown (writes `subtitles: <language> (online)`).

use egsob_core::{
    Fetched, OnlineSubtitle, Playback, Store, SubtitleFetch, SubtitleSearch, Watch, log,
};

/// The search, what it found, the fetch going on and the daily limit, if it was reached.
#[derive(Default)]
pub(in crate::screen) struct Online {
    search: Option<SubtitleSearch>,
    searched: bool,
    found: Vec<OnlineSubtitle>,
    fetch: Option<(SubtitleFetch, OnlineSubtitle)>,
    limit: Option<String>,
}

impl Online {
    /// Starts searching for `watch`'s subtitles, the first time only.
    pub(in crate::screen) fn search(&mut self, store: Option<&Store>, watch: &Watch) {
        if !self.searched {
            self.searched = true;
            self.search = Some(SubtitleSearch::start(store, watch));
        }
    }

    /// Starts fetching subtitle `n` of those found, unless one is being fetched.
    pub(in crate::screen) fn fetch(&mut self, store: Option<&Store>, n: usize) {
        let Some(subtitle) = self.found.get(n) else {
            return;
        };
        if self.fetch.is_none() {
            let fetch = SubtitleFetch::start(store, subtitle);
            self.fetch = Some((fetch, subtitle.clone()));
        }
    }

    /// The subtitles found so far.
    pub(in crate::screen) fn found(&self) -> &[OnlineSubtitle] {
        &self.found
    }

    /// The note under them: `Searching…`, `Downloading…`, the daily limit, or nothing.
    pub(in crate::screen) fn note(&self) -> String {
        if self.search.is_some() {
            "Searching…".to_owned()
        } else if self.fetch.is_some() {
            "Downloading…".to_owned()
        } else if let Some(until) = &self.limit {
            format!("Daily OpenSubtitles limit reached {until}")
                .trim_end()
                .to_owned()
        } else {
            String::new()
        }
    }

    /// Takes what the search found and what the fetch gave; a fetched file plays at once.
    pub(in crate::screen) fn poll(&mut self, playback: Playback) {
        if let Some(found) = self.search.as_ref().and_then(SubtitleSearch::poll) {
            log::info(&format!("subtitles: {} found online", found.len()));
            self.found = found;
            self.search = None;
        }
        let Some(fetched) = self.fetch.as_ref().and_then(|(fetch, _)| fetch.poll()) else {
            return;
        };
        let Some((_, subtitle)) = self.fetch.take() else {
            return;
        };
        match fetched {
            Fetched::File(path) => {
                let added = playback.add_subtitle(&path, &subtitle.label, &subtitle.language);
                match added {
                    Ok(()) => log::info(&format!("subtitles: {} (online)", subtitle.language)),
                    Err(error) => log::warn(&format!("subtitles: {error}")),
                }
            }
            Fetched::Limit(until) => {
                log::warn(&format!("opensubtitles: daily limit reached until {until}"));
                self.limit = Some(until_text(&until));
            }
            Fetched::Failed(reason) => log::warn(&format!("subtitles: {reason}")),
        }
    }
}

/// `until 13:03 UTC` from the API's `2026-12-24T13:03:15.000Z`; another text is dropped.
fn until_text(until: &str) -> String {
    let time = until.split_once('T').map(|(_, time)| time);
    match time.and_then(|time| time.get(..5)) {
        Some(clock) if clock.as_bytes().get(2) == Some(&b':') => format!("until {clock} UTC"),
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests;
