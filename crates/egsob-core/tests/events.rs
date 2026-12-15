// SPDX-License-Identifier: GPL-3.0-only
//! Loading media and playback events through core (TV player; no video surface in CI).

use std::thread;
use std::time::{Duration, Instant};

use egsob_core::{Playback, PlaybackEvent};

/// Calls `probe` every 50 ms until it returns `Some`, for at most 10 s.
fn wait_for<T>(mut probe: impl FnMut() -> Option<T>) -> T {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        if let Some(value) = probe() {
            return value;
        }
        assert!(Instant::now() < deadline, "timed out after 10 s");
        thread::sleep(Duration::from_millis(50));
    }
}

#[test]
fn no_event_before_anything_is_loaded() {
    assert!(Playback::start().unwrap().next_event().is_none());
}

#[test]
fn a_missing_file_fails_with_a_playback_reason() {
    let playback = Playback::start().unwrap();
    playback.load("/nonexistent/egsob-test.mp4").unwrap();
    let event = wait_for(|| playback.next_event());
    let PlaybackEvent::Failed(error) = event else {
        panic!("expected Failed, got {event:?}");
    };
    assert!(
        error
            .to_string()
            .starts_with("the video could not be opened"),
        "{error}"
    );
}
