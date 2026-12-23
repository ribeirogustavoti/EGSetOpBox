// SPDX-License-Identifier: GPL-3.0-only
//! The playing item's tracks through core (TV player, nothing loaded).

use std::path::Path;

use egsob_core::{Playback, SubtitleSize, Track, TrackKind};

#[test]
fn nothing_loaded_has_no_tracks() {
    let playback = Playback::start().unwrap();
    assert_eq!(playback.tracks().unwrap(), Vec::<Track>::new());
}

#[test]
fn subtitles_can_be_turned_off_without_tracks() {
    let playback = Playback::start().unwrap();
    playback.select_track(TrackKind::Subtitle, None).unwrap();
}

#[test]
fn a_missing_subtitle_file_is_refused() {
    let playback = Playback::start().unwrap();
    let missing = Path::new("/nonexistent/x.srt");
    assert!(playback.add_subtitle(missing, "x", "eng").is_err());
}

#[test]
fn every_subtitle_size_is_taken() {
    let playback = Playback::start().unwrap();
    for size in [
        SubtitleSize::Small,
        SubtitleSize::Medium,
        SubtitleSize::Large,
    ] {
        playback.set_subtitle_size(size).unwrap();
    }
}

#[test]
fn sizes_are_stored_named_and_stepped() {
    assert_eq!(SubtitleSize::from_setting(None), SubtitleSize::Medium);
    assert_eq!(
        SubtitleSize::from_setting(Some("huge")),
        SubtitleSize::Medium
    );
    assert_eq!(
        SubtitleSize::from_setting(Some("large")),
        SubtitleSize::Large
    );
    assert_eq!(SubtitleSize::Small.setting(), "small");
    assert_eq!(SubtitleSize::Large.name(), "Large");
    assert_eq!(SubtitleSize::Medium.step(false), SubtitleSize::Large);
    assert_eq!(SubtitleSize::Large.step(false), SubtitleSize::Large);
    assert_eq!(SubtitleSize::Medium.step(true), SubtitleSize::Small);
    assert_eq!(SubtitleSize::Small.step(true), SubtitleSize::Small);
}
