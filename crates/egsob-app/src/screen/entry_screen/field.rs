// SPDX-License-Identifier: GPL-3.0-only
//! The text being typed on the text-entry screen (Chat Master D-270, D-276): what the keys
//! do to it and how it shows.

use super::super::keyboard::Key;

/// The longest text the field takes, in characters (D-276).
pub const MAX_CHARS: usize = 256;

/// What a key asks of the app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntryOutcome {
    /// Keep typing.
    Stay,
    /// Store this text.
    Done(String),
    /// Leave without storing: Cancel, Back, or Done with an empty field (D-276).
    Cancel,
}

/// The typed text, Shift, and whether the text shows as dots.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Field {
    text: String,
    shift: bool,
    hidden: bool,
}

impl Field {
    /// An empty field; `hidden` shows each character as a dot (the password, D-269).
    pub fn new(hidden: bool) -> Self {
        Self {
            hidden,
            ..Self::default()
        }
    }

    /// Whether the next letter is a capital.
    pub fn shift(&self) -> bool {
        self.shift
    }

    /// What the field shows: the text, or one `•` per character.
    pub fn shown(&self) -> String {
        if self.hidden {
            "•".repeat(self.text.chars().count())
        } else {
            self.text.clone()
        }
    }

    /// Adds `c` at the end, unless the field is full.
    pub fn type_char(&mut self, c: char) {
        if self.text.chars().count() < MAX_CHARS {
            self.text.push(c);
        }
    }

    /// Does the on-screen key `key` (D-270, D-276): Shift makes the next letter a capital
    /// and turns off after it.
    pub fn press(&mut self, key: Key) -> EntryOutcome {
        match key {
            Key::Char(c) if self.shift => {
                c.to_uppercase().for_each(|c| self.type_char(c));
                self.shift = false;
            }
            Key::Char(c) => self.type_char(c),
            Key::Shift => self.shift = !self.shift,
            Key::Space => self.type_char(' '),
            Key::Backspace => {
                self.text.pop();
            }
            Key::Clear => self.text.clear(),
            Key::Done if self.text.is_empty() => return EntryOutcome::Cancel,
            Key::Done => return EntryOutcome::Done(self.text.clone()),
            Key::Cancel => return EntryOutcome::Cancel,
        }
        EntryOutcome::Stay
    }
}

#[cfg(test)]
mod tests;
