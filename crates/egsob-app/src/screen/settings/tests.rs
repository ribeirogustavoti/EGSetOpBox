// SPDX-License-Identifier: GPL-3.0-only
//! Settings categories, rows and focus.

use egsob_core::Action;

use super::{CATEGORIES, Category, Outcome, SettingsFocus};

#[test]
fn starts_on_the_first_category_and_stops_at_both_ends() {
    let mut focus = SettingsFocus::default();
    assert_eq!((focus.category(), focus.row()), (Category::ApiKeys, None));
    focus.act(Action::Up);
    assert_eq!(focus.category(), Category::ApiKeys);
    for _ in 0..CATEGORIES.len() {
        focus.act(Action::Down);
    }
    assert_eq!(focus.category(), Category::About);
}

#[test]
fn right_or_ok_enters_and_back_goes_up_then_closes() {
    let mut focus = SettingsFocus::default();
    assert_eq!(focus.act(Action::Right), Outcome::Stay);
    assert_eq!(focus.row(), Some(0));
    for _ in 0..5 {
        focus.act(Action::Down);
    }
    assert_eq!(focus.row(), Some(3));
    assert_eq!(focus.act(Action::Back), Outcome::Stay);
    assert_eq!(focus.row(), None);
    focus.act(Action::Ok);
    assert_eq!(focus.row(), Some(0));
    focus.act(Action::Back);
    assert_eq!(focus.act(Action::Back), Outcome::Close);
}

#[test]
fn the_mouse_focuses_categories_and_rows_on_screen_only() {
    let mut focus = SettingsFocus::default();
    focus.hover_category(5);
    focus.hover_row(2);
    assert_eq!((focus.category(), focus.row()), (Category::About, Some(2)));
    focus.hover_row(4);
    assert_eq!(focus.row(), Some(2));
    focus.hover_category(6);
    assert_eq!((focus.category_index(), focus.row()), (5, Some(2)));
    focus.hover_category(4);
    assert_eq!((focus.category(), focus.row()), (Category::Logging, None));
}

#[test]
fn ok_left_and_right_on_a_row_are_for_the_app() {
    let mut focus = SettingsFocus::default();
    for _ in 0..4 {
        focus.act(Action::Down);
    }
    assert_eq!(focus.act(Action::Left), Outcome::Stay);
    focus.act(Action::Ok);
    for action in [Action::Ok, Action::Left, Action::Right] {
        let row = Outcome::Row {
            category: Category::Logging,
            row: 0,
            action,
        };
        assert_eq!(focus.act(action), row);
    }
}

#[test]
fn every_category_but_addons_has_fixed_rows() {
    let names: Vec<&str> = CATEGORIES.iter().map(|category| category.name()).collect();
    assert_eq!(
        names,
        [
            "API keys",
            "OpenSubtitles account",
            "RTBF Auvio account",
            "Add-ons",
            "Logging",
            "About"
        ]
    );
    assert!(
        (CATEGORIES.iter())
            .all(|category| category.labels().is_empty() == (*category == Category::Addons))
    );
}

#[test]
fn the_addons_category_has_a_row_per_addon_and_none_without_addons() {
    let mut focus = SettingsFocus::new(2);
    focus.hover_category(3);
    assert_eq!((focus.category(), focus.rows()), (Category::Addons, 2));
    focus.act(Action::Right);
    focus.act(Action::Down);
    focus.act(Action::Down);
    assert_eq!(
        focus.act(Action::Ok),
        Outcome::Row {
            category: Category::Addons,
            row: 1,
            action: Action::Ok
        }
    );
    let mut empty = SettingsFocus::default();
    empty.hover_category(3);
    assert_eq!(empty.act(Action::Ok), Outcome::Stay);
    assert_eq!(empty.row(), None);
    empty.hover_row(0);
    assert_eq!(empty.row(), None);
}

#[test]
fn the_account_and_key_rows_name_their_secrets() {
    let secrets: Vec<Option<&str>> = (CATEGORIES.iter())
        .flat_map(|category| (0..category.labels().len()).map(|row| category.secret(row)))
        .collect();
    assert_eq!(
        secrets[..9],
        [
            Some("tmdb.api_key"),
            None,
            Some("opensubtitles.api_key"),
            None,
            Some("opensubtitles.username"),
            Some("opensubtitles.password"),
            Some("auvio.username"),
            Some("auvio.password"),
            None
        ]
    );
    assert!(secrets[9..].iter().all(Option::is_none));
}

#[test]
fn the_clear_rows_name_the_key_they_remove() {
    let keys = Category::ApiKeys;
    let cleared: Vec<Option<&str>> = (0..5).map(|row| keys.cleared(row)).collect();
    assert_eq!(
        cleared,
        [
            None,
            Some("tmdb.api_key"),
            None,
            Some("opensubtitles.api_key"),
            None
        ]
    );
    assert_eq!(keys.labels()[1], "Clear TMDB API key");
    assert_eq!(Category::OpenSubtitles.cleared(1), None);
}
