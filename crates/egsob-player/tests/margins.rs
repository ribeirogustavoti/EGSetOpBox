// SPDX-License-Identifier: GPL-3.0-only
//! The video in a corner (Chat Master D-438) against real libmpv (headless).

use egsob_player::{Margins, Player, PlayerConfig};

fn headless() -> Player {
    let config = PlayerConfig {
        video_output: "null".to_owned(),
        audio_output: "null".to_owned(),
        log_level: "warn".to_owned(),
    };
    let Ok(player) = Player::new(&config) else {
        panic!("no headless player");
    };
    player
}

#[test]
fn the_video_goes_to_a_corner_and_back() {
    let player = headless();
    let corner = Margins {
        left: 0.73,
        top: 0.04,
        right: 0.02,
        bottom: 0.71,
    };
    assert!(player.set_margins(corner).is_ok());
    assert!(player.set_margins(Margins::default()).is_ok());
}

#[test]
fn a_margin_past_the_window_is_rejected() {
    let player = headless();
    let past = Margins {
        left: 1.5,
        ..Margins::default()
    };
    let Err(error) = player.set_margins(past) else {
        panic!("a margin past the window was accepted");
    };
    assert!(
        error.to_string().contains("video-margin-ratio-left"),
        "{error}"
    );
}
