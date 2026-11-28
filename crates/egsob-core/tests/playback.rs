// SPDX-License-Identifier: GPL-3.0-only
//! The playback service starts the TV player (no video surface: CI has no OpenGL).

use egsob_core::Playback;

#[test]
fn starts_the_tv_player() {
    Playback::start().unwrap();
}

#[test]
fn playback_can_move_to_another_thread() {
    fn assert_send<T: Send + Copy>() {}
    assert_send::<Playback>();
}
