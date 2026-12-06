// SPDX-License-Identifier: GPL-3.0-only
//! mpv's message level (Chat Master D-203) against real libmpv (headless).

use egsob_player::{Player, PlayerConfig, PlayerError};

fn headless(log_level: &str) -> Result<Player, PlayerError> {
    Player::new(&PlayerConfig {
        video_output: "null".to_owned(),
        audio_output: "null".to_owned(),
        log_level: log_level.to_owned(),
    })
}

#[test]
fn tv_config_writes_warnings() {
    assert_eq!(PlayerConfig::tv().log_level, "warn");
}

#[test]
fn every_mpv_level_is_accepted() {
    for level in ["no", "error", "warn", "info", "v", "debug"] {
        assert!(headless(level).is_ok(), "{level}");
    }
}

#[test]
fn an_unknown_level_is_rejected_at_init() {
    let Err(error) = headless("loud") else {
        panic!("an unknown level was accepted");
    };
    assert!(
        error.to_string().starts_with("cannot initialise libmpv: "),
        "{error}"
    );
}
