// SPDX-License-Identifier: GPL-3.0-only
//! The focus and the scroll of a list: Live TV's channels and the guide grid's (Chat Master
//! D-250, D-257, D-311).

/// The focused item and the first row on screen; the focus is always on screen.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ListFocus {
    len: usize,
    /// The rows that fit on the screen.
    rows: usize,
    focus: usize,
    top: usize,
}

impl ListFocus {
    /// A list of `len` items, `rows` of them on screen, with the first one focused.
    #[must_use]
    pub fn new(len: usize, rows: usize) -> Self {
        Self {
            len,
            rows,
            focus: 0,
            top: 0,
        }
    }

    /// The focused item.
    #[must_use]
    pub fn focus(&self) -> usize {
        self.focus
    }

    /// The first item on screen.
    #[must_use]
    pub fn top(&self) -> usize {
        self.top
    }

    /// Moves the focus by `rows`, stopping at the first and the last item (no wrap).
    pub fn step(&mut self, rows: isize) {
        let last = self.len.saturating_sub(1);
        self.set(self.focus.saturating_add_signed(rows).min(last));
    }

    /// Focuses `index` (the last item when past the end) and scrolls it on screen.
    pub fn set(&mut self, index: usize) {
        self.focus = index.min(self.len.saturating_sub(1));
        if self.focus < self.top {
            self.top = self.focus;
        } else if self.focus >= self.top + self.rows {
            self.top = self.focus + 1 - self.rows;
        }
    }
}

#[cfg(test)]
mod tests;
