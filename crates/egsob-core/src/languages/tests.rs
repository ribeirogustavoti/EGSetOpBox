// SPDX-License-Identifier: GPL-3.0-only
//! The languages' tags and the subtitle that turns on by itself (Chat Master D-29).

use super::{Language, auto_subtitle, language};
use crate::playback::{Track, TrackKind};

/// A track `id` of `kind` in `language`, playing when `selected`.
fn track(id: i64, kind: TrackKind, language: Option<&str>, selected: bool) -> Track {
    Track {
        id,
        kind,
        language: language.map(str::to_owned),
        title: None,
        selected,
    }
}

#[test]
fn tags_of_every_form_give_their_language() {
    for tag in ["pt-BR", "pt_br", "POB", "pb"] {
        assert_eq!(language(tag), Some(Language::PortugueseBrazil), "{tag}");
    }
    assert_eq!(language("por"), Some(Language::Portuguese));
    assert_eq!(language("eng"), Some(Language::English));
    assert_eq!(language("fre"), Some(Language::French));
    assert_eq!(language("fra"), Some(Language::French));
    assert_eq!(language("dut"), Some(Language::Dutch));
    assert_eq!(language("nl"), Some(Language::Dutch));
    assert_eq!(language("jpn"), None);
    assert_eq!(language(""), None);
}

#[test]
fn a_film_in_another_language_gets_the_first_subtitle_of_the_order() {
    let tracks = [
        track(1, TrackKind::Audio, Some("jpn"), true),
        track(2, TrackKind::Subtitle, Some("fre"), false),
        track(3, TrackKind::Subtitle, Some("eng"), false),
        track(4, TrackKind::Subtitle, Some("pt-BR"), false),
        track(5, TrackKind::Subtitle, Some("pt-BR"), false),
    ];
    assert_eq!(auto_subtitle(&tracks), Some(4));
    assert_eq!(auto_subtitle(&tracks[..3]), Some(3));
}

#[test]
fn sound_the_viewer_reads_gets_no_subtitle() {
    for sound in ["eng", "por", "fre", "nl"] {
        let tracks = [
            track(1, TrackKind::Audio, Some(sound), true),
            track(2, TrackKind::Subtitle, Some("pt-BR"), false),
        ];
        assert_eq!(auto_subtitle(&tracks), None, "{sound}");
    }
}

#[test]
fn sound_of_no_known_language_gets_no_subtitle() {
    for sound in [None, Some("und")] {
        let tracks = [
            track(1, TrackKind::Audio, sound, true),
            track(2, TrackKind::Subtitle, Some("eng"), false),
        ];
        assert_eq!(auto_subtitle(&tracks), None);
    }
}

#[test]
fn subtitles_in_other_languages_or_without_one_are_not_picked() {
    let tracks = [
        track(1, TrackKind::Audio, Some("kor"), false),
        track(2, TrackKind::Audio, Some("jpn"), true),
        track(3, TrackKind::Subtitle, Some("spa"), false),
        track(4, TrackKind::Subtitle, None, false),
    ];
    assert_eq!(auto_subtitle(&tracks), None);
    assert_eq!(auto_subtitle(&[]), None);
}
