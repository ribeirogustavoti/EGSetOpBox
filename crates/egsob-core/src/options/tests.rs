// SPDX-License-Identifier: GPL-3.0-only
//! The options' pages, focus, rows and choices (Chat Master D-429).

use super::{Listed, OPTIONS_ROWS, OptionsMenu, OptionsOutcome, track_label};
use crate::action::Action;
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

/// The lists of `tracks`.
fn on(tracks: &[Track]) -> Listed<'_> {
    Listed::new(tracks)
}

/// A film in Japanese with two subtitles, the English one on.
fn film() -> Vec<Track> {
    vec![
        track(1, TrackKind::Audio, Some("jpn"), true),
        track(2, TrackKind::Subtitle, Some("pt-BR"), false),
        track(3, TrackKind::Subtitle, Some("eng"), true),
    ]
}

#[test]
fn the_menu_shows_what_plays() {
    let options = OptionsMenu::default();
    let (title, rows, focus) = options.view(on(&film()));
    assert_eq!(title, "Options");
    assert_eq!(focus, 0);
    assert_eq!(rows[0].label, "Subtitles");
    assert_eq!(rows[0].value, "English");
    assert_eq!(rows[1].label, "Audio");
    assert_eq!(rows[1].value, "jpn");
    let (_, rows, _) = options.view(on(&[]));
    assert_eq!(rows[0].value, "Off");
}

#[test]
fn ok_opens_the_subtitles_and_picks_one() {
    let mut options = OptionsMenu::default();
    assert_eq!(options.act(Action::Ok, on(&film())), OptionsOutcome::Stay);
    let (title, rows, _) = options.view(on(&film()));
    assert_eq!(title, "Subtitles");
    let labels: Vec<_> = rows.iter().map(|row| row.label.as_str()).collect();
    assert_eq!(labels, ["Off", "Português (Brasil)", "English"]);
    assert!(rows[2].playing && !rows[0].playing);
    options.act(Action::Down, on(&film()));
    assert_eq!(
        options.act(Action::Ok, on(&film())),
        OptionsOutcome::Select(TrackKind::Subtitle, Some(2))
    );
}

#[test]
fn off_turns_the_subtitles_off() {
    let mut options = OptionsMenu::default();
    options.act(Action::Ok, on(&film()));
    assert_eq!(
        options.act(Action::Ok, on(&film())),
        OptionsOutcome::Select(TrackKind::Subtitle, None)
    );
}

#[test]
fn the_audio_list_has_no_off() {
    let mut options = OptionsMenu::default();
    options.act(Action::Down, on(&film()));
    options.act(Action::Ok, on(&film()));
    let (title, rows, _) = options.view(on(&film()));
    assert_eq!(title, "Audio");
    assert_eq!(rows.len(), 1);
    assert_eq!(
        options.act(Action::Ok, on(&film())),
        OptionsOutcome::Select(TrackKind::Audio, Some(1))
    );
}

#[test]
fn back_returns_to_the_menu_then_closes() {
    let mut options = OptionsMenu::default();
    options.act(Action::Down, on(&film()));
    options.act(Action::Ok, on(&film()));
    assert_eq!(options.act(Action::Back, on(&film())), OptionsOutcome::Stay);
    let (title, _, focus) = options.view(on(&film()));
    assert_eq!((title, focus), ("Options", 1));
    assert_eq!(
        options.act(Action::Back, on(&film())),
        OptionsOutcome::Close
    );
    assert_eq!(
        options.act(Action::Options, on(&film())),
        OptionsOutcome::Close
    );
}

#[test]
fn the_focus_stays_in_the_list_and_scrolls() {
    let mut tracks = vec![track(1, TrackKind::Audio, None, true)];
    tracks.extend((2..14).map(|id| track(id, TrackKind::Subtitle, None, false)));
    let mut options = OptionsMenu::default();
    options.act(Action::Up, on(&tracks));
    options.act(Action::Ok, on(&tracks));
    for _ in 0..20 {
        options.act(Action::Down, on(&tracks));
    }
    let (_, rows, focus) = options.view(on(&tracks));
    assert_eq!(rows.len(), OPTIONS_ROWS);
    assert_eq!(focus, OPTIONS_ROWS - 1);
    assert_eq!(rows[OPTIONS_ROWS - 1].label, "Track 13");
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
