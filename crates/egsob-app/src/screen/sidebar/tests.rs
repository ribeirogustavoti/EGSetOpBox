// SPDX-License-Identifier: GPL-3.0-only
//! The sidebar's entries.

use super::{Entry, MENU};

#[test]
fn the_entries_are_in_screen_order_with_add_ons_before_settings() {
    let names: Vec<&str> = MENU.iter().map(|entry| entry.name()).collect();
    assert_eq!(
        names,
        [
            "Home", "Live TV", "Movies", "Series", "Search", "Add-ons", "Settings"
        ]
    );
    assert_eq!(Entry::Home.index(), 0);
    assert_eq!(Entry::Addons.index(), 5);
    assert_eq!(Entry::Settings.index(), 6);
}
