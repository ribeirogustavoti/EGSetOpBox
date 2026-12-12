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
    name: &'static str,
    /// The row's name, shown at the top.
    title: &'static str,
    field: Field,
    keyboard: KeyboardFocus,
}

impl EntryScreen {
    /// Opens the screen for the secret `name` of the row `title`, with an empty field;
    /// `hidden` shows the text as dots.
    pub fn new(name: &'static str, title: &'static str, hidden: bool) -> Self {
        Self {
            name,
            title,
            field: Field::new(hidden),
            keyboard: KeyboardFocus::default(),
        }
    }

    /// The secret being edited.
    pub fn name(&self) -> &'static str {
        self.name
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
        window.set_entry_title(self.title.into());
        window.set_entry_text(self.field.shown().into());
        window.set_entry_keys(ModelRc::new(VecModel::from(keys)));
        window.set_entry_key(i32::try_from(self.keyboard.index()).unwrap_or_default());
    }
}
