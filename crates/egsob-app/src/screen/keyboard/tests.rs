// SPDX-License-Identifier: GPL-3.0-only
//! On-screen keyboard keys, places and focus.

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
    assert_eq!(row(3), "z x c v b n m");
    assert_eq!(row(4), "Shift - _ . @ Space Backspace Clear Done Cancel");
    assert_eq!(keys.len(), 46);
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
fn the_focus_starts_on_q() {
    assert_eq!(key(&KeyboardFocus::default()), Key::Char('q'));
}
