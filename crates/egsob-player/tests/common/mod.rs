// SPDX-License-Identifier: GPL-3.0-only
//! Helpers shared by the player integration tests.

use std::thread;
use std::time::{Duration, Instant};

use egsob_player::{Player, PlayerConfig};

/// A 10 s generated test pattern (video only).
pub const TEST_VIDEO: &str = "av://lavfi:testsrc=duration=10:size=320x240:rate=25";

/// A 10 s generated 440 Hz tone (audio only).
pub const TEST_AUDIO: &str = "av://lavfi:sine=frequency=440:duration=10";

/// A player without video or audio devices.
#[must_use]
pub fn headless() -> Player {
    let config = PlayerConfig {
        video_output: "null".to_owned(),
        audio_output: "null".to_owned(),
        log_level: "warn".to_owned(),
    };
    match Player::new(&config) {
        Ok(player) => player,
        Err(error) => panic!("cannot create a headless player: {error}"),
    }
}

/// Calls `probe` every 50 ms until it returns `Some`, for at most 10 s.
#[must_use]
pub fn wait_for<T>(mut probe: impl FnMut() -> Option<T>) -> T {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        if let Some(value) = probe() {
            return value;
        }
        assert!(Instant::now() < deadline, "timed out after 10 s");
        thread::sleep(Duration::from_millis(50));
    }
}
