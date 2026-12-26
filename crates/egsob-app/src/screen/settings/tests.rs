// SPDX-License-Identifier: GPL-3.0-only
//! Settings categories, rows and focus.

use egsob_core::Action;

use super::{CATEGORIES, Category, Outcome, ROWS, SettingsFocus};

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
    focus.hover_category(6);
    focus.hover_row(2);
    assert_eq!((focus.category(), focus.row()), (Category::About, Some(2)));
    focus.hover_row(4);
    assert_eq!(focus.row(), Some(2));
    focus.hover_category(7);
    assert_eq!((focus.category_index(), focus.row()), (6, Some(2)));
    focus.hover_category(5);
    assert_eq!((focus.category(), focus.row()), (Category::Logging, None));
}

#[test]
fn ok_left_and_right_on_a_row_are_for_the_app() {
    let mut focus = SettingsFocus::default();
    for _ in 0..5 {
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
        [
            "API keys",
            "OpenSubtitles account",
            "Subtitles",
            "Torrents",
            "Bluetooth",
            "Logging",
            "About"
        ]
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
        (Category::Addons, 3, Some(2))
    );
    focus.act(Action::Up);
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

/// The Add-ons section of 5 rows with the focus on the trash of row 3, its first add-on.
fn on_the_trash() -> SettingsFocus {
    let mut focus = SettingsFocus::addons(5);
    focus.set_on_trash(true);
    assert_eq!((focus.row(), focus.on_trash()), (Some(3), true));
    focus
}

#[test]
fn the_focus_goes_to_the_trash_of_a_row_and_back() {
    let mut focus = on_the_trash();
    focus.set_on_trash(false);
    assert_eq!((focus.row(), focus.on_trash()), (Some(3), false));
    let mut categories = SettingsFocus::default();
    categories.set_on_trash(true);
    assert!(!categories.on_trash(), "no row has the focus");
}

#[test]
fn up_down_and_back_leave_the_trash() {
    for (action, row) in [(Action::Up, 2), (Action::Down, 4), (Action::Back, 3)] {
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
    for (rows, row) in [(4, 3), (2, 1), (6, 3)] {
        let mut focus = on_the_trash();
        focus.set_addon_rows(rows);
        assert_eq!((focus.row(), focus.on_trash()), (Some(row), false));
    }
}

/// The Add-ons section of `rows` rows with the focus on the last one.
fn on_the_last_row(rows: usize) -> SettingsFocus {
    let mut focus = SettingsFocus::addons(rows);
    for _ in 0..rows {
        focus.act(Action::Down);
    }
    focus
}

/// The focused row and the first row on screen after each `action`, `times` times.
fn scrolled(focus: &mut SettingsFocus, action: Action, times: usize) -> Vec<(usize, usize)> {
    (0..times)
        .map(|_| {
            focus.act(action);
            (focus.row().unwrap(), focus.top())
        })
        .collect()
}

#[test]
fn down_and_up_scroll_only_to_keep_the_focus_on_screen() {
    let mut focus = SettingsFocus::addons(9);
    assert_eq!((focus.row(), focus.top()), (Some(3), 0));
    focus.act(Action::Up);
    focus.act(Action::Up);
    assert_eq!(
        scrolled(&mut focus, Action::Down, 8),
        [
            (2, 0),
            (3, 0),
            (4, 0),
            (5, 0),
            (6, 1),
            (7, 2),
            (8, 3),
            (8, 3)
        ]
    );
    assert_eq!(
        scrolled(&mut focus, Action::Up, 9),
        [
            (7, 3),
            (6, 3),
            (5, 3),
            (4, 3),
            (3, 3),
            (2, 2),
            (1, 1),
            (0, 0),
            (0, 0)
        ]
    );
}

#[test]
fn rows_that_all_fit_do_not_scroll() {
    let focus = on_the_last_row(ROWS);
    assert_eq!((focus.row(), focus.top()), (Some(ROWS - 1), 0));
}

#[test]
fn the_mouse_on_a_scrolled_page_focuses_the_row_under_it() {
    let mut focus = on_the_last_row(9);
    for (place, row) in [(0, 3), (2, 5), (5, 8)] {
        focus.hover_row(place);
        assert_eq!((focus.row(), focus.top()), (Some(row), 3));
    }
    focus.hover_row(6);
    assert_eq!((focus.row(), focus.top()), (Some(8), 3), "past the end");
}

#[test]
fn no_place_is_empty_under_the_last_row_after_rows_go_away() {
    for (rows, row, top) in [(8, 7, 2), (6, 5, 0), (3, 2, 0)] {
        let mut focus = on_the_last_row(9);
        focus.set_addon_rows(rows);
        assert_eq!((focus.row(), focus.top()), (Some(row), top));
    }
    let mut focus = on_the_last_row(9);
    focus.hover_row(1);
    focus.set_addon_rows(8);
    assert_eq!((focus.row(), focus.top()), (Some(4), 2));
}

#[test]
fn bluetooth_has_its_search_then_its_speakers() {
    let mut focus = SettingsFocus::default();
    for _ in 0..4 {
        focus.act(Action::Down);
    }
    assert_eq!((focus.category(), focus.rows()), (Category::Bluetooth, 1));
    focus.set_speaker_rows(2);
    focus.act(Action::Ok);
    for _ in 0..3 {
        focus.act(Action::Down);
    }
    assert_eq!((focus.rows(), focus.row()), (3, Some(2)));
    focus.set_speaker_rows(1);
    assert_eq!(focus.row(), Some(1));
}
