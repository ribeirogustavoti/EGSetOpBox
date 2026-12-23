// SPDX-License-Identifier: GPL-3.0-only
//! The box's languages for subtitles, in order (Chat Master D-29), and the subtitle that
//! turns on by itself when the sound is in none of them.

#[cfg(test)]
mod tests;

use crate::playback::{Track, TrackKind};

/// A language the viewer reads, first preferred first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Language {
    /// Portuguese of Brazil.
    PortugueseBrazil,
    /// Portuguese, the country not said.
    Portuguese,
    /// English.
    English,
    /// French.
    French,
    /// Dutch.
    Dutch,
}

/// The language of tag `tag`, in any case: two letters (`en`), three (`eng`, `fre`,
/// `fra`) or with a region (`pt-BR`, `pt_br`); `OpenSubtitles`' `pob` and `pb` are Portuguese
/// of Brazil. `None` for any other language.
#[must_use]
pub fn language(tag: &str) -> Option<Language> {
    let tag = tag.trim().to_ascii_lowercase().replace('_', "-");
    let language = match tag.as_str() {
        "pt-br" | "pob" | "pb" => Language::PortugueseBrazil,
        "pt" | "por" | "pt-pt" => Language::Portuguese,
        "en" | "eng" => Language::English,
        "fr" | "fre" | "fra" => Language::French,
        "nl" | "dut" | "nld" => Language::Dutch,
        _ => return None,
    };
    Some(language)
}

/// The subtitle track of `tracks` that turns on by itself: none when the sound plays in a
/// language the viewer reads, or in a language not known; else the subtitle in the first
/// language of the order, the first one listed of that language.
#[must_use]
pub fn auto_subtitle(tracks: &[Track]) -> Option<i64> {
    let sound = (tracks.iter())
        .find(|track| track.kind == TrackKind::Audio && track.selected)?
        .language
        .as_deref()?;
    if language(sound).is_some() || sound.eq_ignore_ascii_case("und") {
        return None;
    }
    (tracks.iter())
        .filter(|track| track.kind == TrackKind::Subtitle)
        .filter_map(|track| Some((language(track.language.as_deref()?)?, track.id)))
        .min_by_key(|(language, _)| *language)
        .map(|(_, id)| id)
}
