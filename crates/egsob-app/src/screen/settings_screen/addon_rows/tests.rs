// SPDX-License-Identifier: GPL-3.0-only
//! The rows of the Add-ons page: their order, what each one shows, the rows on screen, their
//! keys and the mouse.

use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use egsob_core::{Action, AddonSummary, LoadedAddons, Store};
use slint::Model;

use super::{AddonRow, facts, named_item};
use crate::logging::Logging;
use crate::screen::settings_screen::SettingsScreen;
use crate::screen::settings_screen::addon_page::AddonPage;
use crate::ui::{AddonItem, AddonsView};

/// Two channels of a manifest.
const CHANNELS: [&str; 2] = [
    "\n[[channel]]\nname = \"A\"\nurl = \"https://example.org/a.m3u8\"\n",
    "\n[[channel]]\nname = \"B\"\nurl = \"https://example.org/b.m3u8\"\n",
];

/// Loads `One`, with a description and one channel, `Two`, with two channels and no
/// description, then add-ons with one channel up to `count`.
fn load_addons(dir: &Path, count: usize, store: Option<&Store>) -> LoadedAddons {
    let names = ["One", "Two", "Three", "Four", "Five", "Six", "Seven"];
    for (index, name) in names.iter().enumerate().take(count) {
        let folder = dir.join(format!("addons/test.a{index}"));
        fs::create_dir_all(&folder).unwrap();
        let mut manifest = format!(
            "[addon]\nid = \"test.a{index}\"\nname = \"{name}\"\nversion = \"1.{index}.0\"\napi = 1\n"
        );
        if index == 0 {
            manifest.push_str("description = \"News all day\"\n");
        }
        manifest.push_str(CHANNELS[0]);
        if index == 1 {
            manifest.push_str(CHANNELS[1]);
        }
        fs::write(folder.join("manifest.toml"), manifest).unwrap();
    }
    LoadedAddons::load(&dir.join("addons"), store)
}

/// The open Add-ons section of `count` loaded add-ons, without a Stremio add-on, and its
/// folder.
fn open_section(name: &str, count: usize) -> (SettingsScreen, PathBuf) {
    let dir = std::env::temp_dir().join(format!("egsob-app-rows-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("addons")).unwrap();
    let store = Store::open_in(&dir).unwrap();
    let addons = load_addons(&dir, count, Some(&store));
    let mut screen = SettingsScreen::new(Ok(store), Logging::init(), addons);
    screen.open_addons();
    (screen, dir)
}

/// Adds the Stremio add-on `Example`, served once on a local port, for at most 10 s.
fn add_stremio(screen: &mut SettingsScreen) {
    const MANIFEST: &str =
        r#"{"id":"x","name":"Example","resources":["stream"],"types":["movie"]}"#;
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let _request_length = stream.read(&mut [0; 1024]);
            let length = MANIFEST.len();
            let head =
                format!("HTTP/1.1 200 OK\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n");
            stream.write_all((head + MANIFEST).as_bytes()).ok();
        }
    });
    (screen.stremio).add(&format!("http://{address}/manifest.json"));
    let deadline = Instant::now() + Duration::from_secs(10);
    while !screen.poll_stremio() {
        assert!(Instant::now() < deadline, "timed out after 10 s");
        thread::sleep(Duration::from_millis(20));
    }
}

/// What the page shows.
fn view(screen: &SettingsScreen) -> AddonsView {
    screen.addons_view(screen.focus.as_ref().unwrap())
}

/// The names of the rows on screen.
fn names(screen: &SettingsScreen) -> Vec<String> {
    (view(screen).rows.iter())
        .map(|item| item.name.into())
        .collect()
}

/// The row at `place` on screen.
fn item(screen: &SettingsScreen, place: usize) -> AddonItem {
    view(screen).rows.row_data(place).unwrap()
}

/// The focused row on screen, and whether the focus is on its trash.
fn focused(screen: &SettingsScreen) -> (i32, bool) {
    let view = view(screen);
    (view.focus, view.on_trash)
}

#[test]
fn the_account_browse_and_add_rows_come_first_then_the_loaded_and_the_stremio_addons() {
    let rows: Vec<AddonRow> = (0..7).map(|row| AddonRow::at(row, 2)).collect();
    assert_eq!(
        rows,
        [
            AddonRow::Account,
            AddonRow::Browse,
            AddonRow::Add,
            AddonRow::Loaded(0),
            AddonRow::Loaded(1),
            AddonRow::Stremio(0),
            AddonRow::Stremio(1),
        ]
    );
    assert_eq!(AddonRow::at(0, 0), AddonRow::Account);
    assert_eq!(AddonRow::at(1, 0), AddonRow::Browse);
    assert_eq!(AddonRow::at(2, 0), AddonRow::Add);
    assert_eq!(AddonRow::at(3, 0), AddonRow::Stremio(0));
}

#[test]
fn the_page_shows_the_rows_in_order_and_the_settings_do_not_show_it() {
    let (mut screen, dir) = open_section("order", 2);
    add_stremio(&mut screen);
    assert!(view(&screen).visible);
    assert_eq!(
        names(&screen),
        [
            "Stremio account",
            "Browse add-ons",
            "Add Stremio add-on",
            "One",
            "Two",
            "Example"
        ]
    );
    screen.open();
    assert_eq!(view(&screen), AddonsView::default());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_second_row_browses_and_the_third_reads_adding_while_an_addon_is_being_added() {
    let (mut screen, dir) = open_section("adding", 1);
    let add_row = AddonItem {
        add: true,
        name: "Add Stremio add-on".into(),
        ..AddonItem::default()
    };
    let browse_row = AddonItem {
        add: true,
        name: "Browse add-ons".into(),
        state: "Community add-ons".into(),
        ..AddonItem::default()
    };
    assert_eq!(
        (item(&screen, 1), item(&screen, 2)),
        (browse_row, add_row.clone())
    );
    (screen.stremio).add("http://127.0.0.1:1/manifest.json");
    let adding = AddonItem {
        state: "adding…".into(),
        ..add_row
    };
    assert_eq!(item(&screen, 2), adding);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_loaded_addon_shows_its_description_facts_and_switch() {
    let (mut screen, dir) = open_section("loaded", 2);
    let one = AddonItem {
        description: "News all day".into(),
        facts: "1.0.0 · 1 channel".into(),
        on: true,
        ..named_item("One")
    };
    let mut two = AddonItem {
        facts: "1.1.0 · 2 channels".into(),
        on: true,
        ..named_item("Two")
    };
    assert_eq!(
        (item(&screen, 3), item(&screen, 4)),
        (one.clone(), two.clone())
    );
    assert!(screen.on_addon_row(4, Action::Left), "turned off");
    two.on = false;
    assert_eq!((item(&screen, 3), item(&screen, 4)), (one, two));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn without_a_database_an_addon_is_unavailable() {
    let dir = std::env::temp_dir().join(format!("egsob-app-rows-none-{}", std::process::id()));
    let addons = load_addons(&dir, 1, None);
    let mut screen = SettingsScreen::new(Err("no database".to_owned()), Logging::init(), addons);
    screen.open_addons();
    let one = item(&screen, 3);
    assert_eq!((one.state.as_str(), one.on), ("unavailable", false));
    assert_eq!(one.facts, "1.0.0 · 1 channel");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_stremio_addon_shows_its_trash_and_its_switch() {
    let (mut screen, dir) = open_section("stremio", 1);
    add_stremio(&mut screen);
    let mut example = AddonItem {
        stremio: true,
        on: true,
        ..named_item("Example")
    };
    assert_eq!(item(&screen, 4), example);
    screen.act(Action::Down);
    screen.act(Action::Ok);
    example.on = false;
    assert_eq!(item(&screen, 4), example);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn an_addons_tile_and_facts_come_from_its_name_version_and_channels() {
    let item = named_item("Jovem Pan News");
    assert_eq!(
        (item.name.as_str(), item.initials.as_str()),
        ("Jovem Pan News", "JP")
    );
    assert_eq!(item.hue, crate::screen::tile::hue("Jovem Pan News"));
    for (channels, text) in [
        (0, "1.1.0 · 0 channels"),
        (1, "1.1.0 · 1 channel"),
        (3, "1.1.0 · 3 channels"),
    ] {
        let summary = AddonSummary {
            description: String::new(),
            version: "1.1.0".to_owned(),
            channels,
        };
        assert_eq!(facts(&summary), text);
    }
}

#[test]
fn at_most_six_rows_show_and_the_focus_counts_from_the_first_one() {
    let (mut screen, dir) = open_section("scroll", 7);
    assert_eq!(
        names(&screen),
        [
            "Stremio account",
            "Browse add-ons",
            "Add Stremio add-on",
            "One",
            "Two",
            "Three"
        ]
    );
    assert_eq!(focused(&screen), (3, false));
    for _ in 0..7 {
        screen.act(Action::Down);
    }
    let last = ["Two", "Three", "Four", "Five", "Six", "Seven"];
    assert_eq!(names(&screen), last);
    assert_eq!(focused(&screen), (5, false));
    screen.act(Action::Up);
    assert_eq!(names(&screen), last);
    assert_eq!(focused(&screen), (4, false));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_mouse_on_the_trash_focuses_it_only_on_a_stremio_addon() {
    let (mut screen, dir) = open_section("mouse", 1);
    add_stremio(&mut screen);
    for (place, on_trash, focus) in [
        (0, true, (0, false)),
        (1, true, (1, false)),
        (3, true, (3, false)),
        (4, false, (4, false)),
        (4, true, (4, true)),
        (3, true, (3, false)),
        (4, true, (4, true)),
        (4, false, (4, false)),
    ] {
        screen.hover_addon(place, on_trash);
        assert_eq!(focused(&screen), focus, "place {place}, trash {on_trash}");
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_click_removes_on_the_trash_and_is_ok_elsewhere_on_the_row() {
    let (mut screen, dir) = open_section("click", 1);
    add_stremio(&mut screen);
    screen.hover_addon(4, false);
    screen.act(Action::Ok);
    assert!(!item(&screen, 4).on, "turned off, not removed");
    screen.hover_addon(4, true);
    screen.act(Action::Ok);
    assert_eq!(
        names(&screen),
        [
            "Stremio account",
            "Browse add-ons",
            "Add Stremio add-on",
            "One"
        ]
    );
    assert_eq!(focused(&screen), (3, false));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn ok_opens_the_first_addons_page_and_above_it_the_text_entry() {
    let (mut screen, dir) = open_section("keys", 2);
    assert!(!screen.act(Action::Ok));
    assert_eq!(screen.page.map(AddonPage::index), Some(0));
    assert!(!screen.is_typing());
    screen.open_addons();
    for action in [Action::Up, Action::Left, Action::Right] {
        assert!(!screen.act(action));
    }
    assert!(!screen.is_typing());
    assert!(!screen.act(Action::Ok));
    assert!(screen.is_typing() && screen.page.is_none());
    fs::remove_dir_all(dir).unwrap();
}
