// SPDX-License-Identifier: GPL-3.0-only
//! The options' pages, focus, rows and choices (Chat Master D-442, D-453).

use super::{Listed, OPTIONS_ROWS, OptionsMenu, OptionsOutcome, track_label};
use crate::action::Action;
use crate::playback::{Track, TrackKind};
use crate::speakers::Speaker;
use crate::subtitles::{OnlineSubtitle, SubtitleSource};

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

#[test]
fn subtitles_found_online_follow_the_tracks_then_the_note() {
    let tracks = film();
    let online = [OnlineSubtitle {
        language: "pt-BR".to_owned(),
        label: "Film.2010.1080p".to_owned(),
        source: SubtitleSource::OpenSubtitles(21),
    }];
    let listed = Listed::new(&tracks).with_online(&online, "Searching…");
    let mut options = OptionsMenu::default();
    assert!(!options.on_subtitles());
    options.act(Action::Ok, listed);
    assert!(options.on_subtitles());
    let (_, rows, _) = options.view(listed);
    let labels: Vec<_> = rows.iter().map(|row| row.label.as_str()).collect();
    assert_eq!(
        labels,
        [
            "Off",
            "Português (Brasil)",
            "English",
            "Português (Brasil)",
            "Searching…"
        ]
    );
    assert_eq!(rows[3].value, "Film.2010.1080p");
    for _ in 0..3 {
        options.act(Action::Down, listed);
    }
    assert_eq!(options.act(Action::Ok, listed), OptionsOutcome::Fetch(0));
    options.act(Action::Down, listed);
    assert_eq!(options.act(Action::Ok, listed), OptionsOutcome::Stay);
}

#[test]
fn the_audio_list_has_nothing_from_online() {
    let tracks = film();
    let online = [OnlineSubtitle {
        language: "en".to_owned(),
        label: "x".to_owned(),
        source: SubtitleSource::OpenSubtitles(1),
    }];
    let listed = Listed::new(&tracks).with_online(&online, "Searching…");
    let mut options = OptionsMenu::default();
    options.act(Action::Down, listed);
    options.act(Action::Ok, listed);
    assert_eq!(options.view(listed).1.len(), 1);
}

/// A connected speaker and a paired one, then one only found.
fn speakers() -> Vec<Speaker> {
    let speaker = |name: &str, paired, connected| Speaker {
        address: format!("{name}-address"),
        name: name.to_owned(),
        paired,
        connected,
    };
    vec![
        speaker("Flip", true, true),
        speaker("New", false, false),
        speaker("Kitchen", true, false),
    ]
}

#[test]
fn the_output_lists_the_tv_and_the_paired_speakers() {
    let (speakers, tracks) = (speakers(), film());
    let listed = on(&tracks).with_speakers(&speakers);
    let mut options = OptionsMenu::default();
    let (_, rows, _) = options.view(listed);
    assert_eq!(
        (rows[2].label.as_str(), rows[2].value.as_str()),
        ("Audio output", "Flip")
    );
    options.act(Action::Down, listed);
    options.act(Action::Down, listed);
    options.act(Action::Ok, listed);
    let (title, rows, _) = options.view(listed);
    assert_eq!(title, "Audio output");
    let labels: Vec<_> = rows
        .iter()
        .map(|row| (row.label.as_str(), row.playing))
        .collect();
    assert_eq!(labels, [("TV", false), ("Flip", true), ("Kitchen", false)]);
    assert_eq!(
        options.act(Action::Ok, listed),
        OptionsOutcome::Output(None)
    );
    options.act(Action::Down, listed);
    options.act(Action::Down, listed);
    assert_eq!(
        options.act(Action::Ok, listed),
        OptionsOutcome::Output(Some(2))
    );
}

#[test]
fn without_a_speaker_the_tv_plays() {
    let mut options = OptionsMenu::default();
    let (_, rows, _) = options.view(on(&film()));
    assert_eq!(rows[2].value, "TV");
    options.act(Action::Down, on(&film()));
    options.act(Action::Down, on(&film()));
    options.act(Action::Ok, on(&film()));
    let (_, rows, _) = options.view(on(&film()));
    assert_eq!(rows.len(), 1);
    assert!(rows[0].playing);
}

#[test]
fn each_key_opens_its_own_options() {
    let options = OptionsMenu::opened_by(Action::Options).unwrap_or_default();
    assert_eq!(options, OptionsMenu::default());
    let subtitles = OptionsMenu::opened_by(Action::Subtitles).unwrap_or_default();
    assert!(subtitles.on_subtitles());
    assert_eq!(subtitles.view(on(&film())).0, "Subtitles");
    let sound = OptionsMenu::opened_by(Action::Audio).unwrap_or_default();
    let (title, rows, _) = sound.view(on(&film()));
    assert_eq!(title, "Sound");
    let labels: Vec<_> = rows.iter().map(|row| row.label.as_str()).collect();
    assert_eq!(labels, ["Audio", "Audio output"]);
    assert_eq!(OptionsMenu::opened_by(Action::Ok), None);
}

#[test]
fn back_on_the_subtitles_key_list_closes_at_once() {
    let mut options = OptionsMenu::opened_by(Action::Subtitles).unwrap_or_default();
    assert_eq!(
        options.act(Action::Back, on(&film())),
        OptionsOutcome::Close
    );
}

#[test]
fn back_on_the_sound_lists_goes_to_the_sound_menu() {
    let mut options = OptionsMenu::opened_by(Action::Audio).unwrap_or_default();
    options.act(Action::Down, on(&film()));
    options.act(Action::Ok, on(&film()));
    assert_eq!(options.view(on(&film())).0, "Audio output");
    assert_eq!(options.act(Action::Back, on(&film())), OptionsOutcome::Stay);
    let (title, _, focus) = options.view(on(&film()));
    assert_eq!((title, focus), ("Sound", 1));
    assert_eq!(
        options.act(Action::Back, on(&film())),
        OptionsOutcome::Close
    );
}

#[test]
fn any_of_the_three_keys_closes_them() {
    for key in [Action::Options, Action::Subtitles, Action::Audio] {
        let mut options = OptionsMenu::opened_by(Action::Audio).unwrap_or_default();
        assert_eq!(options.act(key, on(&film())), OptionsOutcome::Close);
    }
}
