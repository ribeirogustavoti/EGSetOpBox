// SPDX-License-Identifier: GPL-3.0-only
//! The stored Stremio add-ons and the keys on their rows.

use std::fs;
use std::io::{self, Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant};

use egsob_core::{Action, LoadedAddons, Store};
use slint::Model;

use super::StremioRows;
use crate::logging::Logging;
use crate::screen::settings_screen::SettingsScreen;
use crate::ui::AddonsView;

const MANIFEST: &str = r#"{"id":"x","name":"Example","resources":["stream"],"types":["movie"]}"#;

fn temp_dir(name: &str) -> io::Result<PathBuf> {
    let dir = std::env::temp_dir().join(format!("egsob-app-stremio-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// Serves the manifest once on a local port; its URL.
fn serve_manifest() -> io::Result<String> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let url = format!("http://{}/manifest.json", listener.local_addr()?);
    thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let mut request = [0; 1024];
            let _request_length = stream.read(&mut request);
            let head = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                MANIFEST.len()
            );
            stream.write_all(head.as_bytes()).ok();
            stream.write_all(MANIFEST.as_bytes()).ok();
        }
    });
    Ok(url)
}

/// Adds the add-on at `url` and waits until it is done, for at most 10 s.
fn add(rows: &mut StremioRows, store: &Store, url: &str) {
    rows.add(url);
    assert!(rows.is_adding());
    let deadline = Instant::now() + Duration::from_secs(10);
    while !rows.poll(store) {
        assert!(Instant::now() < deadline, "timed out after 10 s");
        thread::sleep(Duration::from_millis(20));
    }
}

/// The open Add-ons section with `count` Stremio add-ons `Example` and no other, its focus
/// on the first one, and its folder.
fn open_section(name: &str, count: usize) -> (SettingsScreen, PathBuf) {
    let dir = temp_dir(name).unwrap();
    let store = Store::open_in(&dir).unwrap();
    let mut rows = StremioRows::load(Some(&store));
    for _ in 0..count {
        add(&mut rows, &store, &serve_manifest().unwrap());
    }
    let mut screen = SettingsScreen::new(Ok(store), Logging::init(), LoadedAddons::default());
    screen.open_addons();
    (screen, dir)
}

/// What the page shows.
fn view(screen: &SettingsScreen) -> AddonsView {
    screen.addons_view(screen.focus.as_ref().unwrap())
}

/// The name of each row, and `On` or `Off` for an add-on's switch.
fn shown(screen: &SettingsScreen) -> Vec<(String, String)> {
    (view(screen).rows.iter())
        .map(|item| {
            let switch = if item.on { "On" } else { "Off" };
            row(&item.name, if item.add { "" } else { switch })
        })
        .collect()
}

fn row(label: &str, value: &str) -> (String, String) {
    (label.to_owned(), value.to_owned())
}

#[test]
fn without_addons_there_is_nothing_to_turn_on_or_remove() {
    let dir = temp_dir("none").unwrap();
    let store = Store::open_in(&dir).unwrap();
    let mut rows = StremioRows::load(Some(&store));
    assert_eq!((rows.len(), rows.enabled_count()), (0, 0));
    assert!(!rows.is_adding());
    assert_eq!((rows.name(0), rows.is_on(0)), ("", false));
    assert!(!rows.toggle(0, &store));
    assert!(!rows.remove(0, &store));
    assert!(!rows.take_changed());
    fs::remove_dir_all(dir).unwrap();
}

/// The rows of a store in a new folder with the add-on `Example`, its changes taken.
fn with_example(name: &str) -> (StremioRows, Store, PathBuf) {
    let dir = temp_dir(name).unwrap();
    let store = Store::open_in(&dir).unwrap();
    let mut rows = StremioRows::load(Some(&store));
    assert!(!rows.take_changed());
    add(&mut rows, &store, &serve_manifest().unwrap());
    assert!(rows.take_changed(), "added");
    assert!(!rows.take_changed());
    (rows, store, dir)
}

#[test]
fn an_added_addon_is_stored_but_not_a_bad_url() {
    let (mut rows, store, dir) = with_example("add");
    assert!(!rows.is_adding());
    assert_eq!((rows.name(0), rows.is_on(0)), ("Example", true));
    add(&mut rows, &store, "https://example.org/not-a-manifest");
    assert_eq!((rows.len(), rows.enabled_count()), (1, 1));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn an_addon_is_turned_off_and_on_and_removed() {
    let (mut rows, store, dir) = with_example("rows");
    for on in [false, true] {
        assert!(rows.toggle(0, &store));
        assert_eq!((rows.is_on(0), rows.enabled_count()), (on, usize::from(on)));
        assert!(rows.take_changed(), "turned on or off");
    }
    assert!(rows.remove(0, &store));
    assert!(rows.take_changed(), "removed");
    assert_eq!(rows.len(), 0);
    assert_eq!(StremioRows::load(Some(&store)).len(), 0);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn past_the_last_addon_nothing_changes() {
    let (mut rows, store, dir) = with_example("past");
    assert!(!rows.toggle(1, &store));
    assert!(!rows.remove(1, &store));
    assert!(!rows.take_changed());
    assert_eq!((rows.len(), rows.is_on(0)), (1, true));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn ok_on_a_stremio_row_turns_it_off_and_on() {
    let (mut screen, dir) = open_section("toggle", 1);
    let first = [
        row("Stremio account", ""),
        row("Browse add-ons", ""),
        row("Add Stremio add-on", ""),
    ];
    assert_eq!(shown(&screen)[..3], first);
    assert_eq!(shown(&screen)[3..], [row("Example", "On")]);
    screen.act(Action::Ok);
    assert_eq!(shown(&screen)[3..], [row("Example", "Off")]);
    screen.act(Action::Ok);
    assert_eq!(shown(&screen)[3..], [row("Example", "On")]);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn right_then_ok_removes_a_stremio_addon() {
    let (mut screen, dir) = open_section("trash", 1);
    screen.act(Action::Right);
    assert_eq!((view(&screen).focus, view(&screen).on_trash), (3, true));
    screen.act(Action::Ok);
    assert_eq!(
        shown(&screen),
        [
            row("Stremio account", ""),
            row("Browse add-ons", ""),
            row("Add Stremio add-on", "")
        ]
    );
    let focus = screen.focus.as_ref().unwrap();
    assert_eq!((focus.row(), focus.on_trash()), (Some(2), false));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn after_a_move_ok_does_not_remove() {
    let (mut screen, dir) = open_section("moves", 1);
    let moves: [fn(&mut SettingsScreen); 4] = [
        |screen| {
            screen.act(Action::Left);
        },
        |screen| {
            screen.act(Action::Down);
        },
        |screen| {
            screen.act(Action::Up);
            screen.act(Action::Down);
        },
        |screen| screen.hover_row(3),
    ];
    for (index, leave) in moves.into_iter().enumerate() {
        screen.act(Action::Right);
        assert!(view(&screen).on_trash);
        leave(&mut screen);
        screen.act(Action::Ok);
        let value = if index % 2 == 0 { "Off" } else { "On" };
        assert_eq!(shown(&screen)[3..], [row("Example", value)], "move {index}");
    }
    fs::remove_dir_all(dir).unwrap();
}
