// SPDX-License-Identifier: GPL-3.0-only
//! Frame statistics (Chat Master D-204) against real libmpv (headless).

mod common;

use egsob_player::PlayerEvent;

#[test]
fn no_frame_stats_without_media() {
    assert_eq!(common::headless().frame_stats(), None);
}

#[test]
fn a_playing_video_has_frame_stats() {
    let player = common::headless();
    player.load(common::TEST_VIDEO).unwrap();
    let started = common::wait_for(|| player.next_event());
    assert!(matches!(started, PlayerEvent::Started), "{started:?}");
    let stats = common::wait_for(|| player.frame_stats());
    assert!(stats.decoder_dropped >= 0, "{stats:?}");
    assert!(stats.output_dropped >= 0, "{stats:?}");
}

#[test]
fn audio_only_has_no_frame_stats() {
    let player = common::headless();
    player.load(common::TEST_AUDIO).unwrap();
    let started = common::wait_for(|| player.next_event());
    assert!(matches!(started, PlayerEvent::Started), "{started:?}");
    assert_eq!(player.frame_stats(), None);
}
