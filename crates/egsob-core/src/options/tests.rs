// SPDX-License-Identifier: GPL-3.0-only
//! A track's name in the options.

use super::track_label;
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
fn labels_name_the_language() {
    assert_eq!(
        track_label(&track(1, TrackKind::Audio, Some("fre"), true)),
        "Français"
    );
    assert_eq!(
        track_label(&track(1, TrackKind::Audio, Some("nl"), true)),
        "Nederlands"
    );
    assert_eq!(
        track_label(&track(1, TrackKind::Audio, Some("por"), true)),
        "Português"
    );
    assert_eq!(
        track_label(&track(4, TrackKind::Audio, None, true)),
        "Track 4"
    );
}
