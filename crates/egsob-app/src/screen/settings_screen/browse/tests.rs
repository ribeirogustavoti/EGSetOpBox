// SPDX-License-Identifier: GPL-3.0-only
//! The `Browse add-ons` page (Chat Master D-486): its rows while the list is read, when it
//! cannot be, and once it came; moving, scrolling, the mouse and Back. No test reaches
//! Cinemeta.

use std::fmt::Write as _;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::thread;
use std::time::{Duration, Instant};

use egsob_core::{Action, Store};
use slint::Model;

use super::{BrowseOutcome, BrowsePage};
use crate::ui::AddonItem;

/// No server listens there.
const NO_LIST: &str = "http://127.0.0.1:1/community.json";

fn store(name: &str) -> Store {
    let dir = std::env::temp_dir().join(format!("egsob-app-browse-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    Store::open_in(&dir).unwrap()
}

/// A community list of `count` add-ons, `Add-on 0`… with the types `movie` and `series`.
fn list(count: usize) -> String {
    let mut addons = String::new();
    for n in 0..count {
        let comma = if n == 0 { "" } else { "," };
        write!(
            addons,
            r#"{comma}{{"transportUrl":"https://a{n}.example.org/manifest.json",
               "manifest":{{"name":"Add-on {n}","description":"Number {n}",
                            "types":["movie","series"]}}}}"#
        )
        .unwrap();
    }
    format!(r#"{{"addons":[{addons}]}}"#)
}

/// Serves `body` to every request on a local port; the list's address.
fn serve(body: String) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}/community.json", listener.local_addr().unwrap());
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { return };
            BufReader::new(&stream).read_line(&mut String::new()).ok();
            let head = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            stream.write_all(head.as_bytes()).ok();
            stream.write_all(body.as_bytes()).ok();
        }
    });
    address
}

/// Polls `page` until the list was read or could not be, for at most 10 s.
fn wait(page: &mut BrowsePage, store: &Store) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while !page.poll(store) {
        assert!(Instant::now() < deadline, "timed out after 10 s");
        thread::sleep(Duration::from_millis(20));
    }
}

/// The rows on screen and the focused one's place.
fn rows(page: &BrowsePage) -> (Vec<AddonItem>, i32) {
    let view = page.view();
    assert!(view.visible && !view.on_trash);
    (view.rows.iter().collect(), view.focus)
}

/// The names and fields of the rows on screen.
fn texts(page: &BrowsePage) -> Vec<(String, String)> {
    (rows(page).0.into_iter())
        .map(|row| (row.name.into(), row.state.into()))
        .collect()
}

fn text(name: &str, state: &str) -> (String, String) {
    (name.to_owned(), state.to_owned())
}

#[test]
fn while_the_list_is_read_one_row_says_so() {
    let page = BrowsePage::open(NO_LIST);
    let (shown, focus) = rows(&page);
    assert_eq!((shown.len(), focus, shown[0].add), (1, 0, true));
    assert_eq!(
        texts(&page),
        [text("Community add-ons", "Loading add-ons…")]
    );
}

#[test]
fn a_list_that_cannot_be_read_shows_one_row_and_ok_reads_it_again() {
    let store = store("failed");
    let mut page = BrowsePage::open(NO_LIST);
    wait(&mut page, &store);
    let failed = text("Cannot read the add-on list", "Press OK to try again");
    assert_eq!(texts(&page), [failed]);
    assert_eq!(page.act(Action::Ok), BrowseOutcome::Stay);
    assert_eq!(texts(&page)[0].1, "Loading add-ons…");
    assert_eq!(page.act(Action::Back), BrowseOutcome::Close);
}

#[test]
fn each_addon_shows_its_tile_types_and_description() {
    let store = store("rows");
    let mut page = BrowsePage::open(&serve(list(2)));
    wait(&mut page, &store);
    let (shown, focus) = rows(&page);
    assert_eq!((shown.len(), focus), (2, 0));
    let first = &shown[0];
    assert_eq!((first.add, first.stremio), (false, false));
    assert_eq!(first.name.as_str(), "Add-on 0");
    assert_eq!(first.initials.as_str(), "A0");
    assert_eq!(first.facts.as_str(), "movie · series");
    assert_eq!(first.description.as_str(), "Number 0");
    assert_eq!(first.state.as_str(), "Install");
    assert_eq!(
        page.addon(1).unwrap().url,
        "https://a1.example.org/manifest.json"
    );
}

#[test]
fn an_empty_list_says_every_addon_is_on_the_box() {
    let store = store("empty");
    let mut page = BrowsePage::open(&serve(list(0)));
    wait(&mut page, &store);
    assert_eq!(texts(&page), [text("Community add-ons", "All on the box")]);
    assert_eq!(page.act(Action::Ok), BrowseOutcome::Stay);
}

#[test]
fn down_scrolls_six_rows_at_a_time_and_stops_at_the_last() {
    let store = store("scroll");
    let mut page = BrowsePage::open(&serve(list(8)));
    wait(&mut page, &store);
    for _ in 0..6 {
        page.act(Action::Down);
    }
    let (shown, focus) = rows(&page);
    assert_eq!((shown.len(), focus), (6, 5));
    assert_eq!(shown[0].name.as_str(), "Add-on 1");
    page.act(Action::Down);
    page.act(Action::Down);
    assert_eq!(rows(&page).1, 5);
    assert_eq!(page.act(Action::Ok), BrowseOutcome::Install(7));
    for _ in 0..7 {
        page.act(Action::Up);
    }
    let (shown, focus) = rows(&page);
    assert_eq!((shown[0].name.as_str(), focus), ("Add-on 0", 0));
}

#[test]
fn the_mouse_focuses_the_row_under_it_but_not_past_the_last() {
    let store = store("mouse");
    let mut page = BrowsePage::open(&serve(list(3)));
    wait(&mut page, &store);
    page.hover(2);
    assert_eq!(page.act(Action::Ok), BrowseOutcome::Install(2));
    page.hover(5);
    assert_eq!(page.act(Action::Ok), BrowseOutcome::Install(2));
}

#[test]
fn an_installed_addon_leaves_and_the_focus_stays_on_the_page() {
    let store = store("installed");
    let mut page = BrowsePage::open(&serve(list(2)));
    wait(&mut page, &store);
    page.act(Action::Down);
    page.set_installing(1);
    assert_eq!(texts(&page)[1], text("Add-on 1", "installing…"));
    page.installed(&[]);
    assert_eq!(
        texts(&page)[1],
        text("Add-on 1", "Install"),
        "not stored: it stays"
    );
    page.set_installing(1);
    page.installed(&["https://a1.example.org/manifest.json"]);
    assert_eq!(texts(&page), [text("Add-on 0", "Install")]);
    assert_eq!(rows(&page).1, 0);
    page.set_installing(0);
    page.installed(&["https://a0.example.org/manifest.json"]);
    assert_eq!(texts(&page), [text("Community add-ons", "All on the box")]);
}
