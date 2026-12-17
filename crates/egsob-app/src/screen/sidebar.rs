// SPDX-License-Identifier: GPL-3.0-only
//! The sidebar's entries (M11): the sections of the box, top to bottom. Pure, tested without
//! a window.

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

#[cfg(test)]
mod tests;
