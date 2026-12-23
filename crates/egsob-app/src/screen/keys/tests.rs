// SPDX-License-Identifier: GPL-3.0-only
//! Keyboard keys as actions and the seek steps (Chat Master D-248).

use egsob_core::Action;

use super::{action, seek_seconds};
use crate::ui::KeyAction;

#[test]
fn keys_give_their_actions() {
    assert_eq!(action(KeyAction::Up), Some(Action::Up));
    assert_eq!(action(KeyAction::Down), Some(Action::Down));
    assert_eq!(action(KeyAction::Left), Some(Action::Left));
    assert_eq!(action(KeyAction::Right), Some(Action::Right));
    assert_eq!(action(KeyAction::Ok), Some(Action::Ok));
    assert_eq!(action(KeyAction::Back), Some(Action::Back));
    assert_eq!(action(KeyAction::PlayPause), Some(Action::PlayPause));
    assert_eq!(action(KeyAction::ChannelUp), Some(Action::ChannelUp));
    assert_eq!(action(KeyAction::ChannelDown), Some(Action::ChannelDown));
    assert_eq!(action(KeyAction::Favourite), Some(Action::Favourite));
    assert_eq!(action(KeyAction::Guide), Some(Action::Guide));
    assert_eq!(action(KeyAction::Options), Some(Action::Options));
    assert_eq!(action(KeyAction::Other), None);
}

#[test]
fn arrows_seek_ten_and_thirty_seconds() {
    assert_eq!(seek_seconds(Action::Left), Some(-10.0));
    assert_eq!(seek_seconds(Action::Right), Some(10.0));
    assert_eq!(seek_seconds(Action::Down), Some(-30.0));
    assert_eq!(seek_seconds(Action::Up), Some(30.0));
}

#[test]
fn rewind_and_fast_forward_seek_thirty_seconds() {
    assert_eq!(seek_seconds(Action::Rewind), Some(-30.0));
    assert_eq!(seek_seconds(Action::FastForward), Some(30.0));
}

#[test]
fn other_actions_do_not_seek() {
    for action in [
        Action::Ok,
        Action::Back,
        Action::PlayPause,
        Action::Play,
        Action::Pause,
        Action::Stop,
        Action::ChannelUp,
        Action::ChannelDown,
        Action::Digit(1),
        Action::Favourite,
        Action::Guide,
    ] {
        assert_eq!(seek_seconds(action), None);
    }
}
