// SPDX-License-Identifier: GPL-3.0-only
//! The text-entry screen on the window: the row being edited, the field and the on-screen
//! keyboard (Chat Master D-270, D-276).

use egsob_core::Action;
use slint::{ModelRc, VecModel};

use super::keyboard::{KeyboardFocus, layout};
use crate::ui::{EntryKey, Placeholder};

/// The open text-entry screen.
#[derive(Debug)]
pub struct EntryScreen {
    /// The row's name, shown at the top.
    title: &'static str,
    keyboard: KeyboardFocus,
}

impl EntryScreen {
    /// Opens the screen for the row `title`, with an empty field.
    pub fn new(title: &'static str) -> Self {
        Self {
            title,
            keyboard: KeyboardFocus::default(),
        }
    }

    /// Does `action`: the arrows move on the keyboard. Returns true when the screen closes:
    /// Back is Cancel (D-270).
    pub fn act(&mut self, action: Action) -> bool {
        match action {
            Action::Back => return true,
            Action::Up | Action::Down | Action::Left | Action::Right => self.keyboard.step(action),
            _ => {}
        }
        false
    }

    /// Shows the screen on `window`.
    pub fn show(&self, window: &Placeholder) {
        let keys: Vec<EntryKey> = (layout().iter())
            .map(|placed| EntryKey {
                label: placed.key.label(false).into(),
                x: placed.x,
                row: i32::try_from(placed.row).unwrap_or_default(),
                width: placed.key.width(),
                small: !matches!(placed.key, super::keyboard::Key::Char(_)),
                active: false,
            })
            .collect();
        window.set_entry_title(self.title.into());
        window.set_entry_text(String::new().into());
        window.set_entry_keys(ModelRc::new(VecModel::from(keys)));
        window.set_entry_key(i32::try_from(self.keyboard.index()).unwrap_or_default());
    }
}
