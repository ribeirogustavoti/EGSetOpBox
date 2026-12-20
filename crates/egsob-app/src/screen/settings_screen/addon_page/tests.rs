// SPDX-License-Identifier: GPL-3.0-only
//! An add-on's page: its rows, its `Enabled` switch and its focus.

use std::fs;

use egsob_core::{Action, AddonFacts, LoadedAddons, Store};

use super::{AddonPage, PageOutcome, PageRow, enabled_row, page_rows, version_value};
use crate::logging::Logging;
use crate::screen::settings_screen::SettingsScreen;
use crate::ui::SettingsRow;

const MANIFEST: &str = r#"
[addon]
id = "test.one"
name = "One"
version = "1.0.0"
api = 1

[[channel]]
name = "HLS"
url = "https://example.org/live.m3u8"
"#;

fn facts(updated: bool) -> AddonFacts {
    AddonFacts {
        id: "x.tv".to_owned(),
        name: "X".to_owned(),
        version: "1.1.0".to_owned(),
        updated,
        account: None,
        account_label: "User name".to_owned(),
    }
}

#[test]
fn an_add_on_with_an_account_shows_its_user_name_and_password() {
    let facts = AddonFacts {
        account: Some("auvio".to_owned()),
        account_label: "E-mail".to_owned(),
        ..facts(false)
    };
    let rows = page_rows(&facts);
    let labels: Vec<&str> = rows.iter().map(|(label, _)| label.as_str()).collect();
    assert_eq!(labels, ["Enabled", "Version", "E-mail", "Password"]);
    assert_eq!(rows[2].1, PageRow::Secret("auvio.username".to_owned()));
    assert_eq!(rows[3].1, PageRow::Secret("auvio.password".to_owned()));
}

#[test]
fn a_page_shows_whether_it_is_enabled_and_its_version() {
    let rows: Vec<PageRow> = page_rows(&facts(true))
        .into_iter()
        .map(|(_, row)| row)
        .collect();
    assert_eq!(rows, [PageRow::Enabled, PageRow::Version]);
    assert_eq!(version_value(&facts(true)), "1.1.0 (updated)");
    assert_eq!(version_value(&facts(false)), "1.1.0 (image)");
}

#[test]
fn the_focus_moves_on_the_page_and_back_closes_it() {
    let mut page = AddonPage::new(2);
    assert_eq!(page.act(Action::Up, 2), PageOutcome::Stay);
    page.act(Action::Down, 2);
    page.act(Action::Down, 2);
    assert_eq!((page.index(), page.row()), (2, 1));
    assert_eq!(page.act(Action::Left, 2), PageOutcome::Row(1, Action::Left));
    page.hover(0, 2);
    page.hover(5, 2);
    assert_eq!(page.act(Action::Ok, 2), PageOutcome::Row(0, Action::Ok));
    assert_eq!(page.act(Action::Back, 2), PageOutcome::Close);
}

/// The `Enabled` row of the open page of the first add-on.
fn shown_enabled(screen: &SettingsScreen) -> SettingsRow {
    let (name, rows) = screen.page_view(AddonPage::new(0)).unwrap();
    assert_eq!((name.as_str(), rows.len()), ("One", 2));
    assert_eq!((rows[1].label.as_str(), rows[1].switch), ("Version", false));
    assert_eq!(rows[1].value, "1.0.0 (image)");
    rows[0].clone()
}

#[test]
fn enabled_is_a_switch_or_its_word_when_the_database_cannot_tell() {
    for (state, switch, on, value) in [
        ("enabled", true, true, ""),
        ("disabled", true, false, ""),
        ("unavailable", false, false, "unavailable"),
    ] {
        let row = enabled_row("Enabled".to_owned(), state.to_owned());
        assert_eq!((row.label.as_str(), row.value.as_str()), ("Enabled", value));
        assert_eq!((row.switch, row.on), (switch, on), "{state}");
    }
}

#[test]
fn ok_left_and_right_turn_the_switch_of_the_page() {
    let dir = std::env::temp_dir().join(format!("egsob-app-page-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("addons/test.one")).unwrap();
    fs::write(dir.join("addons/test.one/manifest.toml"), MANIFEST).unwrap();
    let store = Store::open_in(&dir).unwrap();
    let addons = LoadedAddons::load(&dir.join("addons"), Some(&store));
    let mut screen = SettingsScreen::new(Ok(store), Logging::init(), addons.clone());
    screen.open_addons();
    screen.page = Some(AddonPage::new(0));
    let row = shown_enabled(&screen);
    assert!(row.switch && row.on);
    for (action, on) in [
        (Action::Ok, false),
        (Action::Left, true),
        (Action::Right, false),
    ] {
        assert!(screen.act(action), "the add-on was turned on or off");
        let row = shown_enabled(&screen);
        assert_eq!((row.switch, row.on), (true, on), "{action:?}");
    }
    let closed = SettingsScreen::new(Err("no database".to_owned()), Logging::init(), addons);
    let row = shown_enabled(&closed);
    assert_eq!((row.switch, row.value.as_str()), (false, "unavailable"));
    fs::remove_dir_all(dir).unwrap();
}
