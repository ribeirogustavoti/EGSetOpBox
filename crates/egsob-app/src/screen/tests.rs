// SPDX-License-Identifier: GPL-3.0-only
//! Seek steps of the player keys.

use super::seek_seconds;
use crate::ui::PlayerAction;

#[test]
fn arrows_seek_ten_and_thirty_seconds() {
    assert_eq!(seek_seconds(PlayerAction::BackSmall), Some(-10.0));
    assert_eq!(seek_seconds(PlayerAction::ForwardSmall), Some(10.0));
    assert_eq!(seek_seconds(PlayerAction::BackLarge), Some(-30.0));
    assert_eq!(seek_seconds(PlayerAction::ForwardLarge), Some(30.0));
}

#[test]
fn other_keys_do_not_seek() {
    for action in [
        PlayerAction::PlayPause,
        PlayerAction::NextItem,
        PlayerAction::PreviousItem,
        PlayerAction::Other,
    ] {
        assert_eq!(seek_seconds(action), None);
    }
}
