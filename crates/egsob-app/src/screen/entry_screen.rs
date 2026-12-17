// SPDX-License-Identifier: GPL-3.0-only
//! The text-entry screen on the window: the secret being edited, the field and the
//! on-screen keyboard (Chat Master D-270, D-276).

use egsob_core::Action;
use slint::{ModelRc, VecModel};

use super::keyboard::{Key, KeyboardFocus, layout};
use crate::ui::{EntryKey, Placeholder};

mod field;

pub use field::EntryOutcome;
use field::Field;

/// The open text-entry screen.
#[derive(Debug)]
pub struct EntryScreen {
    /// The secret's name in the store.
    name: String,
    /// The row's name, shown at the top.
    title: String,
    field: Field,
    keyboard: KeyboardFocus,
}

impl EntryScreen {
    /// Opens the screen for the secret `name` of the row `title`, with an empty field;
    /// `hidden` shows the text as dots.
    pub fn new(name: impl Into<String>, title: impl Into<String>, hidden: bool) -> Self {
        Self {
            name: name.into(),
            title: title.into(),
            field: Field::new(hidden),
            keyboard: KeyboardFocus::default(),
        }
    }

    /// The secret being edited.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Does `action` (D-270): the arrows move on the keyboard, OK presses the focused key,
    /// the remote's digits type digits and Back is Cancel.
    pub fn act(&mut self, action: Action) -> EntryOutcome {
        match action {
            Action::Back => return EntryOutcome::Cancel,
            Action::Up | Action::Down | Action::Left | Action::Right => self.keyboard.step(action),
            Action::Ok => return self.field.press(self.keyboard.key()),
            Action::Digit(digit) => self.field.type_char(char::from(b'0' + digit)),
            _ => {}
        }
        EntryOutcome::Stay
    }

    /// The mouse is over key `index` of the keyboard (D-251).
    pub fn hover(&mut self, index: usize) {
        self.keyboard.set(index);
    }

    /// Takes what a USB keyboard typed (D-270): Enter is Done, Escape Cancel, Backspace
    /// deletes, and printable characters are typed; other keys do nothing.
    pub fn typed(&mut self, text: &str) -> EntryOutcome {
        for c in text.chars() {
            let outcome = match c {
                '\n' | '\r' => self.field.press(Key::Done),
                '\u{1b}' => EntryOutcome::Cancel,
                '\u{8}' | '\u{7f}' => self.field.press(Key::Backspace),
                // Slint sends the arrows and the function keys in the private use area.
                c if c.is_control() || ('\u{e000}'..='\u{f8ff}').contains(&c) => EntryOutcome::Stay,
                c => {
                    self.field.type_char(c);
                    EntryOutcome::Stay
                }
            };
            if outcome != EntryOutcome::Stay {
                return outcome;
            }
        }
        EntryOutcome::Stay
    }

    /// Shows the screen on `window`.
    pub fn show(&self, window: &Placeholder) {
        let keys: Vec<EntryKey> = (layout().iter())
            .map(|placed| EntryKey {
                label: placed.key.label(self.field.shift()).into(),
                x: placed.x,
                row: i32::try_from(placed.row).unwrap_or_default(),
                width: placed.key.width(),
                small: !matches!(placed.key, Key::Char(_)),
                active: placed.key == Key::Shift && self.field.shift(),
            })
            .collect();
        window.set_entry_title(self.title.as_str().into());
        window.set_entry_text(self.field.shown().into());
        window.set_entry_keys(ModelRc::new(VecModel::from(keys)));
        window.set_entry_key(i32::try_from(self.keyboard.index()).unwrap_or_default());
    }
}

#[cfg(test)]
mod tests;
