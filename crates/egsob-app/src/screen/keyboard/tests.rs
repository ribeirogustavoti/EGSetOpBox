// SPDX-License-Identifier: GPL-3.0-only
//! On-screen keyboard keys, places and focus.

use egsob_core::Action;

use super::{Key, KeyboardFocus, layout};

/// The focused key.
fn key(focus: &KeyboardFocus) -> Key {
    layout()[focus.index()].key
}

#[test]
fn the_rows_are_qwerty_with_the_word_keys_last() {
    let keys = layout();
    let row = |row: usize| -> String {
        (keys.iter().filter(|placed| placed.row == row))
            .map(|placed| placed.key.label(false))
            .collect::<Vec<_>>()
            .join(" ")
    };
    assert_eq!(row(0), "1 2 3 4 5 6 7 8 9 0");
    assert_eq!(row(1), "q w e r t y u i o p");
    assert_eq!(row(2), "a s d f g h j k l");
    assert_eq!(row(3), "z x c v b n m / :");
    assert_eq!(row(4), "Shift - _ . @ Space Backspace Clear Done Cancel");
    assert_eq!(keys.len(), 48);
}

#[test]
fn rows_are_centred() {
    let keys = layout();
    let first = keys[0];
    let last = keys[9];
    assert!((first.x + last.x + last.key.width()).abs() < 0.01);
    assert!((keys[0].x - -545.0).abs() < 0.01);
}

#[test]
fn letters_show_as_capitals_with_shift() {
    assert_eq!(Key::Char('q').label(true), "Q");
    assert_eq!(Key::Char('1').label(true), "1");
    assert_eq!(Key::Done.label(true), "Done");
}

#[test]
fn the_focus_starts_on_q_and_stops_at_the_edges() {
    let mut focus = KeyboardFocus::default();
    assert_eq!(key(&focus), Key::Char('q'));
    focus.step(Action::Left);
    assert_eq!(key(&focus), Key::Char('q'));
    focus.step(Action::Up);
    focus.step(Action::Up);
    assert_eq!(key(&focus), Key::Char('1'));
    for _ in 0..12 {
        focus.step(Action::Right);
    }
    assert_eq!(key(&focus), Key::Char('0'));
}

#[test]
fn up_and_down_go_to_the_nearest_key() {
    let mut focus = KeyboardFocus::default();
    focus.step(Action::Down);
    assert_eq!(key(&focus), Key::Char('a'));
    focus.step(Action::Down);
    assert_eq!(key(&focus), Key::Char('z'));
    focus.step(Action::Down);
    assert_eq!(key(&focus), Key::Char('.'));
    focus.step(Action::Down);
    assert_eq!(key(&focus), Key::Char('.'));
    for _ in 0..9 {
        focus.step(Action::Right);
    }
    assert_eq!(key(&focus), Key::Cancel);
    focus.step(Action::Up);
    assert_eq!(key(&focus), Key::Char(':'));
}

#[test]
fn the_mouse_focuses_keys_on_screen_only() {
    let mut focus = KeyboardFocus::default();
    focus.set(47);
    assert_eq!(focus.key(), Key::Cancel);
    focus.set(48);
    assert_eq!(focus.key(), Key::Cancel);
}
