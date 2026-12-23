// SPDX-License-Identifier: GPL-3.0-only
//! The playing item's tracks through core (TV player, nothing loaded).

use std::path::Path;

use egsob_core::{Playback, Track, TrackKind};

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
