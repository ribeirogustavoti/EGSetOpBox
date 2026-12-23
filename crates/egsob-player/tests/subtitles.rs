// SPDX-License-Identifier: GPL-3.0-only
//! Choosing tracks, adding a subtitle file and the subtitle size, against real libmpv
//! (headless).

mod common;

use egsob_player::{Track, TrackKind};

/// The subtitle tracks of `tracks`.
fn subtitles(tracks: &[Track]) -> Vec<&Track> {
    (tracks.iter())
        .filter(|track| track.kind == TrackKind::Subtitle)
        .collect()
}

/// A subtitle file with one line for the first 5 s, named after `test`, in the system's
/// temporary folder.
fn subtitle_file(test: &str) -> String {
    let path = std::env::temp_dir().join(format!("egsob-{}-{test}.srt", std::process::id()));
    std::fs::write(&path, "1\n00:00:00,000 --> 00:00:05,000\nOlá\n\n")
        .unwrap_or_else(|e| panic!("{e}"));
    path.to_string_lossy().into_owned()
}

#[test]
fn an_added_subtitle_shows_and_can_be_turned_off() {
    let player = common::headless();
    player.load(common::TEST_VIDEO).unwrap();
    let _duration = common::wait_for(|| player.duration());
    let path = subtitle_file("added");
    player.add_subtitle(&path, "OpenSubtitles", "por").unwrap();
    let tracks = common::wait_for(|| player.tracks().ok().filter(|t| !subtitles(t).is_empty()));
    let added = subtitles(&tracks)[0].clone();
    assert!(added.selected);
    assert_eq!(added.language.as_deref(), Some("por"));
    assert_eq!(added.title.as_deref(), Some("OpenSubtitles"));

    player.select_track(TrackKind::Subtitle, None).unwrap();
    let tracks = player.tracks().unwrap();
    assert!(!subtitles(&tracks)[0].selected);

    player
        .select_track(TrackKind::Subtitle, Some(added.id))
        .unwrap();
    let tracks = player.tracks().unwrap();
    assert!(subtitles(&tracks)[0].selected);
    std::fs::remove_file(&path).ok();
}

#[test]
fn a_missing_track_or_file_is_refused() {
    let player = common::headless();
    player.load(common::TEST_VIDEO).unwrap();
    let _duration = common::wait_for(|| player.duration());
    assert!(
        player
            .add_subtitle("/nonexistent/x.srt", "x", "eng")
            .is_err()
    );
    assert!(player.select_track(TrackKind::Audio, Some(-5)).is_err());
}

#[test]
fn takes_a_subtitle_size() {
    let player = common::headless();
    player.set_subtitle_size(32).unwrap();
}

#[test]
fn the_sound_can_be_turned_off_and_on() {
    let player = common::headless();
    player.load(common::TEST_AUDIO).unwrap();
    let tracks = common::wait_for(|| player.tracks().ok().filter(|list| !list.is_empty()));
    player.select_track(TrackKind::Audio, None).unwrap();
    assert!(!player.tracks().unwrap()[0].selected);
    player
        .select_track(TrackKind::Audio, Some(tracks[0].id))
        .unwrap();
    assert!(player.tracks().unwrap()[0].selected);
}
