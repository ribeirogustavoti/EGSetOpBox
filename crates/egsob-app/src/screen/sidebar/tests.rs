// SPDX-License-Identifier: GPL-3.0-only
//! The sidebar's entries and its focus off Home.

use egsob_core::Action;

use super::{Entry, MENU, Outcome, Sidebar};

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

#[test]
fn without_the_focus_the_sidebar_takes_no_key() {
    let mut sidebar = Sidebar::default();
    assert_eq!(sidebar.act(Action::Ok), None);
    assert_eq!(sidebar.act(Action::Back), None);
}

#[test]
fn up_and_down_show_the_entry_keep_the_focus_and_stay_at_the_ends() {
    let mut sidebar = Sidebar::default();
    sidebar.focus_on(Entry::LiveTv);
    assert_eq!(sidebar.act(Action::Up), Some(Outcome::Show(Entry::Home)));
    assert_eq!(sidebar.focus(), Some(Entry::Home.index()));
    assert_eq!(sidebar.act(Action::Up), Some(Outcome::Stay));
    assert_eq!(
        sidebar.act(Action::Down),
        Some(Outcome::Show(Entry::LiveTv))
    );
    assert_eq!(sidebar.act(Action::Ok), Some(Outcome::Open(Entry::LiveTv)));
    sidebar.focus_on(Entry::Search);
    assert_eq!(
        sidebar.act(Action::Down),
        Some(Outcome::Show(Entry::Addons))
    );
    assert_eq!(
        sidebar.act(Action::Down),
        Some(Outcome::Show(Entry::Settings))
    );
    assert_eq!(sidebar.focus(), Some(Entry::Settings.index()));
    assert_eq!(sidebar.act(Action::Down), Some(Outcome::Stay));
    assert_eq!(
        sidebar.act(Action::Ok),
        Some(Outcome::Open(Entry::Settings))
    );
}

#[test]
fn an_outcome_other_than_stay_takes_the_focus_away() {
    let mut sidebar = Sidebar::default();
    sidebar.focus_on(Entry::Movies);
    assert_eq!(sidebar.act(Action::Ok), Some(Outcome::Open(Entry::Movies)));
    assert_eq!(sidebar.act(Action::Down), None);
    sidebar.focus_on(Entry::LiveTv);
    sidebar.clear();
    assert_eq!(sidebar.act(Action::Ok), None);
}

#[test]
fn right_leaves_back_goes_home_and_digits_pass() {
    let mut sidebar = Sidebar::default();
    sidebar.focus_on(Entry::Settings);
    assert_eq!(sidebar.act(Action::Digit(4)), None);
    assert_eq!(sidebar.act(Action::Left), Some(Outcome::Stay));
    assert_eq!(sidebar.act(Action::Right), Some(Outcome::Leave));
    assert_eq!(sidebar.act(Action::Ok), None);
    sidebar.focus_on(Entry::Addons);
    assert_eq!(sidebar.act(Action::Back), Some(Outcome::Home));
    assert_eq!(sidebar.act(Action::Ok), None);
}
