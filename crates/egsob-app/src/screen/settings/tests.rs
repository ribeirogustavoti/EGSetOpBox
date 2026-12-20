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
    focus.hover_category(3);
    focus.hover_row(2);
    assert_eq!((focus.category(), focus.row()), (Category::About, Some(2)));
    focus.hover_row(4);
    assert_eq!(focus.row(), Some(2));
    focus.hover_category(4);
    assert_eq!((focus.category_index(), focus.row()), (3, Some(2)));
    focus.hover_category(2);
    assert_eq!((focus.category(), focus.row()), (Category::Logging, None));
}

#[test]
fn ok_left_and_right_on_a_row_are_for_the_app() {
    let mut focus = SettingsFocus::default();
    for _ in 0..2 {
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
fn the_settings_have_fixed_rows_and_no_addons_category() {
    let names: Vec<&str> = CATEGORIES.iter().map(|category| category.name()).collect();
    assert_eq!(
        names,
        ["API keys", "OpenSubtitles account", "Logging", "About"]
    );
    assert!(
        CATEGORIES
            .iter()
            .all(|category| !category.labels().is_empty())
    );
    assert!(!SettingsFocus::new(3).is_addons());
    assert_eq!(Category::Addons.labels(), [] as [&str; 0]);
}

#[test]
fn the_addons_section_starts_on_its_first_addon_and_back_leaves_it() {
    let mut focus = SettingsFocus::addons(3);
    assert!(focus.is_addons());
    assert_eq!(focus.categories(), [Category::Addons]);
    assert_eq!(
        (focus.category(), focus.rows(), focus.row()),
        (Category::Addons, 3, Some(1))
    );
    focus.act(Action::Up);
    assert_eq!(focus.row(), Some(0));
    for _ in 0..3 {
        focus.act(Action::Down);
    }
    assert_eq!(
        focus.act(Action::Ok),
        Outcome::Row {
            category: Category::Addons,
            row: 2,
            action: Action::Ok
        }
    );
    assert_eq!(focus.act(Action::Back), Outcome::Close);
    assert_eq!(SettingsFocus::addons(1).row(), Some(0));
    let mut empty = SettingsFocus::addons(0);
    assert_eq!(empty.act(Action::Ok), Outcome::Stay);
    assert_eq!(empty.row(), None);
    empty.hover_row(0);
    assert_eq!(empty.row(), None);
    assert_eq!(empty.act(Action::Back), Outcome::Close);
}

#[test]
fn the_account_and_key_rows_name_their_secrets() {
    let secrets: Vec<Option<&str>> = (CATEGORIES.iter())
        .flat_map(|category| (0..category.labels().len()).map(|row| category.secret(row)))
        .collect();
    assert_eq!(
        secrets[..7],
        [
            Some("tmdb.api_key"),
            None,
            Some("opensubtitles.api_key"),
            None,
            Some("opensubtitles.username"),
            Some("opensubtitles.password"),
            None
        ]
    );
    assert!(secrets[7..].iter().all(Option::is_none));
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

/// The Add-ons section of 4 rows with the focus on the trash of row 2.
fn on_the_trash() -> SettingsFocus {
    let mut focus = SettingsFocus::addons(4);
    focus.act(Action::Down);
    focus.set_on_trash(true);
    assert_eq!((focus.row(), focus.on_trash()), (Some(2), true));
    focus
}

#[test]
fn the_focus_goes_to_the_trash_of_a_row_and_back() {
    let mut focus = on_the_trash();
    focus.set_on_trash(false);
    assert_eq!((focus.row(), focus.on_trash()), (Some(2), false));
    let mut categories = SettingsFocus::default();
    categories.set_on_trash(true);
    assert!(!categories.on_trash(), "no row has the focus");
}

#[test]
fn up_down_and_back_leave_the_trash() {
    for (action, row) in [(Action::Up, 1), (Action::Down, 3), (Action::Back, 2)] {
        let mut focus = on_the_trash();
        focus.act(action);
        assert_eq!(
            (focus.row(), focus.on_trash()),
            (Some(row), false),
            "{action:?}"
        );
    }
    let mut last = SettingsFocus::addons(2);
    last.set_on_trash(true);
    last.act(Action::Down);
    assert_eq!((last.row(), last.on_trash()), (Some(1), false));
}

#[test]
fn the_mouse_on_a_row_leaves_the_trash() {
    for row in [0, 2] {
        let mut focus = on_the_trash();
        focus.hover_row(row);
        assert_eq!((focus.row(), focus.on_trash()), (Some(row), false));
    }
}

#[test]
fn a_change_of_the_number_of_rows_leaves_the_trash() {
    for (rows, row) in [(3, 2), (2, 1), (5, 2)] {
        let mut focus = on_the_trash();
        focus.set_addon_rows(rows);
        assert_eq!((focus.row(), focus.on_trash()), (Some(row), false));
    }
}
