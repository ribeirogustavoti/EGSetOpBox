// SPDX-License-Identifier: GPL-3.0-only
//! Typing on the text-entry screen.

use super::super::super::keyboard::Key;
use super::{EntryOutcome, Field, MAX_CHARS};

fn press_all(field: &mut Field, keys: &[Key]) -> EntryOutcome {
    let mut outcome = EntryOutcome::Stay;
    for &key in keys {
        outcome = field.press(key);
    }
    outcome
}

#[test]
fn keys_type_and_done_gives_the_text() {
    let mut field = Field::new(false);
    let keys = [
        Key::Shift,
        Key::Char('a'),
        Key::Char('b'),
        Key::Space,
        Key::Char('@'),
        Key::Char('1'),
        Key::Char('x'),
        Key::Backspace,
    ];
    assert_eq!(press_all(&mut field, &keys), EntryOutcome::Stay);
    assert_eq!(field.shown(), "Ab @1");
    assert_eq!(
        field.press(Key::Done),
        EntryOutcome::Done("Ab @1".to_owned())
    );
}

#[test]
fn shift_is_for_one_letter_and_turns_off_when_pressed_again() {
    let mut field = Field::new(false);
    field.press(Key::Shift);
    assert!(field.shift());
    field.press(Key::Shift);
    assert!(!field.shift());
    press_all(&mut field, &[Key::Shift, Key::Char('q'), Key::Char('q')]);
    assert_eq!(field.shown(), "Qq");
}

#[test]
fn clear_empties_and_done_on_empty_or_cancel_leave() {
    let mut field = Field::new(false);
    press_all(&mut field, &[Key::Char('k'), Key::Clear]);
    assert_eq!(field.shown(), "");
    assert_eq!(field.press(Key::Done), EntryOutcome::Cancel);
    field.press(Key::Char('k'));
    assert_eq!(field.press(Key::Cancel), EntryOutcome::Cancel);
}

#[test]
fn the_password_shows_dots_and_the_field_stops_at_its_length() {
    let mut field = Field::new(true);
    for _ in 0..=MAX_CHARS {
        field.type_char('s');
    }
    assert_eq!(field.shown(), "•".repeat(MAX_CHARS));
    assert_eq!(
        field.press(Key::Done),
        EntryOutcome::Done("s".repeat(MAX_CHARS))
    );
}
