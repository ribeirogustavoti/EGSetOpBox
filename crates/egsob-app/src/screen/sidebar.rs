// SPDX-License-Identifier: GPL-3.0-only
//! The sidebar on every section (M11): its entries, and its focus on Live TV, Add-ons and
//! Settings, where Back puts the focus on it; on Home the menu's focus is Home's own
//! ([`super::home::HomeFocus`]). Pure state, tested without a window.

use egsob_core::Action;

/// An entry of the sidebar: a section of the box.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Entry {
    /// Home's rows.
    Home,
    /// The channel list.
    LiveTv,
    /// The movies grid.
    Movies,
    /// The series grid.
    Series,
    /// Search.
    Search,
    /// The add-ons: the box's add-ons and the Stremio add-ons.
    Addons,
    /// The settings.
    Settings,
}

/// The sidebar, top to bottom.
pub const MENU: [Entry; 7] = [
    Entry::Home,
    Entry::LiveTv,
    Entry::Movies,
    Entry::Series,
    Entry::Search,
    Entry::Addons,
    Entry::Settings,
];

impl Entry {
    /// The entry's name on screen.
    pub fn name(self) -> &'static str {
        match self {
            Self::Home => "Home",
            Self::LiveTv => "Live TV",
            Self::Movies => "Movies",
            Self::Series => "Series",
            Self::Search => "Search",
            Self::Addons => "Add-ons",
            Self::Settings => "Settings",
        }
    }

    /// The entry's place in [`MENU`].
    pub fn index(self) -> usize {
        MENU.iter().position(|entry| *entry == self).unwrap_or(0)
    }
}

/// What a key on the focused sidebar asks of the app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Nothing more.
    Stay,
    /// Up/Down moved the focus to this entry: its section shows, the focus stays on the
    /// sidebar (D-492).
    Show(Entry),
    /// OK: open the section of this entry.
    Open(Entry),
    /// Right: the focus goes back to the section shown.
    Leave,
    /// Back: go to Home, the focus on Home's entry.
    Home,
}

/// The sidebar's focus off Home: on an entry, or not on the sidebar.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Sidebar {
    focus: Option<usize>,
}

impl Sidebar {
    /// The focus goes to `entry` (Back on Live TV, Add-ons or Settings).
    pub fn focus_on(&mut self, entry: Entry) {
        self.focus = Some(entry.index());
    }

    /// The focus leaves the sidebar.
    pub fn clear(&mut self) {
        self.focus = None;
    }

    /// The focused entry, when the sidebar has the focus.
    #[must_use]
    pub fn focus(&self) -> Option<usize> {
        self.focus
    }

    /// Does `action` when the sidebar has the focus: Up/Down move it and show the entry's
    /// section (D-492), OK opens the entry, Right leaves the sidebar, Back goes to Home, the
    /// number keys are the section's; `None` when the sidebar does not take the action.
    pub fn act(&mut self, action: Action) -> Option<Outcome> {
        let focus = self.focus?;
        let moved = match action {
            Action::Digit(_) => return None,
            Action::Up => focus.saturating_sub(1),
            Action::Down => (focus + 1).min(MENU.len() - 1),
            Action::Ok => return Some(self.leave(Outcome::Open(MENU[focus]))),
            Action::Right => return Some(self.leave(Outcome::Leave)),
            Action::Back => return Some(self.leave(Outcome::Home)),
            _ => return Some(Outcome::Stay),
        };
        if moved == focus {
            return Some(Outcome::Stay);
        }
        self.focus = Some(moved);
        Some(Outcome::Show(MENU[moved]))
    }

    /// The focus leaves the sidebar with `outcome`.
    fn leave(&mut self, outcome: Outcome) -> Outcome {
        self.focus = None;
        outcome
    }
}

#[cfg(test)]
mod tests;
