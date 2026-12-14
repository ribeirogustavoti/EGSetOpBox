// SPDX-License-Identifier: GPL-3.0-only
//! The on-screen keyboard (Chat Master D-270, D-276, D-345): its keys, where they are and
//! the focus, moved with the arrows.

use egsob_core::Action;

/// A key of the on-screen keyboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    /// Types its character.
    Char(char),
    /// The next letter is a capital.
    Shift,
    /// Types a space.
    Space,
    /// Deletes the last character.
    Backspace,
    /// Empties the field.
    Clear,
    /// Stores what was typed.
    Done,
    /// Leaves without storing.
    Cancel,
}

/// The rows of characters, top to bottom; the last row is [`LAST_ROW`]. `/` and `:` type a
/// Stremio add-on's URL (D-345).
const CHAR_ROWS: [&str; 4] = ["1234567890", "qwertyuiop", "asdfghjkl", "zxcvbnm/:"];

/// The bottom row.
const LAST_ROW: [Key; 10] = [
    Key::Shift,
    Key::Char('-'),
    Key::Char('_'),
    Key::Char('.'),
    Key::Char('@'),
    Key::Space,
    Key::Backspace,
    Key::Clear,
    Key::Done,
    Key::Cancel,
];

/// Space between two keys of a row, in pixels.
const GAP: f32 = 10.0;

impl Key {
    /// Its width in pixels (D-276).
    pub fn width(self) -> f32 {
        match self {
            Self::Char(_) => 100.0,
            Self::Space => 320.0,
            Self::Backspace => 220.0,
            Self::Shift | Self::Clear | Self::Done | Self::Cancel => 160.0,
        }
    }

    /// What it shows: a letter as a capital while `shift` is on.
    pub fn label(self, shift: bool) -> String {
        match self {
            Self::Char(c) if shift => c.to_uppercase().collect(),
            Self::Char(c) => c.to_string(),
            Self::Shift => "Shift".to_owned(),
            Self::Space => "Space".to_owned(),
            Self::Backspace => "Backspace".to_owned(),
            Self::Clear => "Clear".to_owned(),
            Self::Done => "Done".to_owned(),
            Self::Cancel => "Cancel".to_owned(),
        }
    }
}

/// A key and its place: its row, from 0 at the top, and its left edge from the middle of the
/// screen, in pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlacedKey {
    /// The key.
    pub key: Key,
    /// Its row.
    pub row: usize,
    /// Its left edge, from the middle of the screen.
    pub x: f32,
}

impl PlacedKey {
    fn centre(&self) -> f32 {
        self.x + self.key.width() / 2.0
    }
}

/// Every key, row by row, each row centred on the screen.
pub fn layout() -> Vec<PlacedKey> {
    let chars = CHAR_ROWS
        .iter()
        .map(|row| row.chars().map(Key::Char).collect());
    let rows: Vec<Vec<Key>> = chars.chain([LAST_ROW.to_vec()]).collect();
    let mut placed = Vec::new();
    for (row, keys) in rows.iter().enumerate() {
        let width: f32 = keys.iter().map(|key| key.width() + GAP).sum::<f32>() - GAP;
        let mut x = -width / 2.0;
        for &key in keys {
            placed.push(PlacedKey { key, row, x });
            x += key.width() + GAP;
        }
    }
    placed
}

/// The focused key, as its index in [`layout`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyboardFocus {
    index: usize,
}

impl Default for KeyboardFocus {
    /// Focus on `q` (D-276).
    fn default() -> Self {
        let index = layout()
            .iter()
            .position(|placed| placed.key == Key::Char('q'));
        Self {
            index: index.unwrap_or_default(),
        }
    }
}

impl KeyboardFocus {
    /// The index in [`layout`] of the focused key.
    pub fn index(&self) -> usize {
        self.index
    }

    /// Focuses the key at `index` in [`layout`]; past the end, nothing changes.
    pub fn set(&mut self, index: usize) {
        if index < layout().len() {
            self.index = index;
        }
    }

    /// The focused key.
    pub fn key(&self) -> Key {
        layout()[self.index].key
    }

    /// Moves with an arrow, without wrapping (D-276): Left/Right along the row, Up/Down to
    /// the key of the next row nearest by position.
    pub fn step(&mut self, action: Action) {
        let keys = layout();
        let current = keys[self.index];
        let row = match action {
            Action::Left | Action::Right => current.row,
            Action::Up => current.row.wrapping_sub(1),
            Action::Down => current.row + 1,
            _ => return,
        };
        let nearest = (keys.iter().enumerate())
            .filter(|(_, placed)| placed.row == row)
            .filter(|(index, _)| match action {
                Action::Left => *index + 1 == self.index,
                Action::Right => *index == self.index + 1,
                _ => true,
            })
            .min_by(|(_, a), (_, b)| {
                let a = (a.centre() - current.centre()).abs();
                a.total_cmp(&(b.centre() - current.centre()).abs())
            });
        if let Some((index, _)) = nearest {
            self.index = index;
        }
    }
}

#[cfg(test)]
mod tests;
