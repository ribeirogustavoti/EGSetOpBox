// SPDX-License-Identifier: GPL-3.0-only
//! Playback events against real libmpv (headless).

mod common;

use egsob_player::PlayerEvent;

/// A 1 s generated test pattern, so that its end comes quickly.
const SHORT_VIDEO: &str = "av://lavfi:testsrc=duration=1:size=160x120:rate=25";

#[test]
fn no_event_without_media() {
    assert!(common::headless().next_event().is_none());
}

#[test]
fn reports_start_and_end_of_a_short_video() {
    let player = common::headless();
    player.load(SHORT_VIDEO).unwrap();
    let started = common::wait_for(|| player.next_event());
    assert!(matches!(started, PlayerEvent::Started), "{started:?}");
    let ended = common::wait_for(|| player.next_event());
    assert!(matches!(ended, PlayerEvent::Ended), "{ended:?}");
}

#[test]
fn reports_a_missing_file_as_failed() {
    let player = common::headless();
    player.load("/nonexistent/egsob-test.mp4").unwrap();
    let event = common::wait_for(|| player.next_event());
    let PlayerEvent::Failed(error) = event else {
        panic!("expected Failed, got {event:?}");
    };
    assert!(
        error
            .to_string()
            .starts_with("the video could not be opened"),
        "{error}"
    );
}

#[test]
fn skips_the_end_of_a_replaced_item() {
    let player = common::headless();
    player.load(common::TEST_AUDIO).unwrap();
    let first = common::wait_for(|| player.next_event());
    assert!(matches!(first, PlayerEvent::Started), "{first:?}");
    player.load(common::TEST_VIDEO).unwrap();
    let second = common::wait_for(|| player.next_event());
    assert!(matches!(second, PlayerEvent::Started), "{second:?}");
}
