// SPDX-License-Identifier: GPL-3.0-only
//! What each row of the Add-ons section is, its label and its keys.

use std::fs;
use std::path::PathBuf;

use egsob_core::{Action, LoadedAddons, Store};

use super::AddonRow;
use crate::logging::Logging;
use crate::screen::settings_screen::SettingsScreen;
use crate::screen::settings_screen::addon_page::AddonPage;

/// The open Add-ons section of the add-ons `One` and `Two`, without a Stremio add-on, and
/// its folder.
fn open_section(name: &str) -> (SettingsScreen, PathBuf) {
    let dir = std::env::temp_dir().join(format!("egsob-app-rows-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    for (id, name) in [("test.one", "One"), ("test.two", "Two")] {
        let folder = dir.join("addons").join(id);
        fs::create_dir_all(&folder).unwrap();
        let manifest = format!(
            "[addon]\nid = \"{id}\"\nname = \"{name}\"\nversion = \"1.0.0\"\napi = 1\n\n\
             [[channel]]\nname = \"HLS\"\nurl = \"https://example.org/live.m3u8\"\n"
        );
        fs::write(folder.join("manifest.toml"), manifest).unwrap();
    }
    let store = Store::open_in(&dir).unwrap();
    let addons = LoadedAddons::load(&dir.join("addons"), Some(&store));
    let mut screen = SettingsScreen::new(Ok(store), Logging::init(), addons);
    screen.open_addons();
    (screen, dir)
}

#[test]
fn the_loaded_addons_come_first_then_the_add_row_and_the_stremio_rows() {
    let rows: Vec<AddonRow> = (0..5).map(|row| AddonRow::at(row, 2)).collect();
    assert_eq!(
        rows,
        [
            AddonRow::Loaded(0),
            AddonRow::Loaded(1),
            AddonRow::Add,
            AddonRow::Stremio(0),
            AddonRow::Stremio(1),
        ]
    );
    assert_eq!(AddonRow::at(0, 0), AddonRow::Add);
    assert_eq!(AddonRow::at(1, 0), AddonRow::Stremio(0));
}

#[test]
fn each_row_has_its_label_and_its_value() {
    let (mut screen, dir) = open_section("labels");
    let shown = |screen: &SettingsScreen| -> Vec<(String, String)> {
        (0..screen.addon_rows())
            .map(|row| (screen.addon_label(row), screen.addon_value(row)))
            .collect()
    };
    let row = |label: &str, value: &str| (label.to_owned(), value.to_owned());
    let add = row("Add Stremio add-on", "");
    assert_eq!(
        shown(&screen),
        [row("One", "enabled"), row("Two", "enabled"), add.clone()]
    );
    assert!(screen.on_addon_row(1, Action::Left), "turned off");
    assert_eq!(
        shown(&screen),
        [row("One", "enabled"), row("Two", "disabled"), add]
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn ok_opens_an_addons_page_or_the_text_entry() {
    let (mut screen, dir) = open_section("keys");
    assert!(!screen.on_addon_row(2, Action::Left));
    assert!(!screen.on_addon_row(2, Action::Right));
    assert!(!screen.is_typing());
    assert!(!screen.on_addon_row(2, Action::Ok));
    assert!(screen.is_typing() && screen.page.is_none());
    screen.open_addons();
    assert!(!screen.on_addon_row(1, Action::Ok));
    assert_eq!(screen.page.map(AddonPage::index), Some(1));
    assert!(!screen.is_typing());
    fs::remove_dir_all(dir).unwrap();
}
