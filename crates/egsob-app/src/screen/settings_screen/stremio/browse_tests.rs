// SPDX-License-Identifier: GPL-3.0-only
//! The `Browse add-ons` row opens its page over the Add-ons section, Back returns to the
//! row, and OK installs an add-on (Chat Master D-486). No test reaches Cinemeta.

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant};

use egsob_core::{Action, LoadedAddons, Store};
use slint::Model;

use crate::logging::Logging;
use crate::screen::settings_screen::SettingsScreen;

/// No server listens there.
const NO_LIST: &str = "http://127.0.0.1:1/community.json";

/// The open Add-ons section with no add-on, its focus on `Browse add-ons`, and its folder.
fn on_browse_row(name: &str) -> (SettingsScreen, PathBuf) {
    let dir = std::env::temp_dir().join(format!(
        "egsob-app-browse-row-{name}-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("addons")).unwrap();
    let store = Store::open_in(&dir).unwrap();
    let addons = LoadedAddons::load(&dir.join("addons"), Some(&store));
    let mut screen = SettingsScreen::new(Ok(store), Logging::init(), addons);
    screen.stremio.catalog = NO_LIST.to_owned();
    screen.open_addons();
    screen.act(Action::Up);
    assert_eq!(screen.focus.as_ref().unwrap().row(), Some(1));
    (screen, dir)
}

/// Serves, on a local port, a community list of `Good` and `Gone`, and `Good`'s manifest;
/// `Gone`'s manifest is not found. The list's address.
fn serve() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let list = r#"{"addons":[
      {"transportUrl":"{base}/good/manifest.json","manifest":{"name":"Good","types":["movie"]}},
      {"transportUrl":"{base}/gone/manifest.json","manifest":{"name":"Gone"}}
    ]}"#
    .replace("{base}", &base);
    let manifest = r#"{"id":"good","name":"Good","resources":["stream"],"types":["movie"]}"#;
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { return };
            let mut line = String::new();
            BufReader::new(&stream).read_line(&mut line).ok();
            let body = match line.split(' ').nth(1) {
                Some("/community.json") => list.as_str(),
                Some("/good/manifest.json") => manifest,
                _ => {
                    stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").ok();
                    continue;
                }
            };
            let head = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            stream.write_all((head + body).as_bytes()).ok();
        }
    });
    format!("{base}/community.json")
}

/// Polls the screen until the list, or the add-on being installed, is done, for at most
/// 10 s.
fn wait(screen: &mut SettingsScreen) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while !screen.poll_stremio() {
        assert!(Instant::now() < deadline, "timed out after 10 s");
        thread::sleep(Duration::from_millis(20));
    }
}

/// The names and fields of the rows on screen.
fn shown(screen: &SettingsScreen) -> Vec<(String, String)> {
    let view = screen.addons_view(screen.focus.as_ref().unwrap());
    (view.rows.iter())
        .map(|item| (item.name.into(), item.state.into()))
        .collect()
}

fn text(name: &str, state: &str) -> (String, String) {
    (name.to_owned(), state.to_owned())
}

#[test]
fn ok_opens_the_page_and_back_returns_to_the_row() {
    let (mut screen, dir) = on_browse_row("back");
    assert!(!screen.act(Action::Ok));
    assert_eq!(
        shown(&screen),
        [text("Community add-ons", "Loading add-ons…")]
    );
    let deadline = Instant::now() + Duration::from_secs(10);
    while !screen.poll_stremio() {
        assert!(Instant::now() < deadline, "timed out after 10 s");
        thread::sleep(Duration::from_millis(20));
    }
    let failed = text("Cannot read the add-on list", "Press OK to try again");
    assert_eq!(shown(&screen), [failed]);
    screen.hover_addon(0, true);
    assert!(!screen.addons_view(screen.focus.as_ref().unwrap()).on_trash);
    screen.act(Action::Back);
    assert!(screen.stremio.browse.is_none() && screen.is_addons());
    assert_eq!(screen.frame_message(), "");
    assert_eq!(screen.focus.as_ref().unwrap().row(), Some(1));
    assert_eq!(
        shown(&screen)[1],
        text("Browse add-ons", "Community add-ons")
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn closing_the_screen_closes_the_page_and_left_or_right_do_not_open_it() {
    let (mut screen, dir) = on_browse_row("close");
    for action in [Action::Left, Action::Right] {
        screen.act(action);
        assert!(screen.stremio.browse.is_none(), "{action:?}");
    }
    screen.act(Action::Ok);
    assert!(screen.stremio.browse.is_some());
    screen.close();
    assert!(screen.stremio.browse.is_none());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn ok_installs_an_addon_and_its_row_leaves_the_page() {
    let (mut screen, dir) = on_browse_row("install");
    screen.stremio.catalog = serve();
    screen.act(Action::Ok);
    wait(&mut screen);
    assert_eq!(
        shown(&screen),
        [text("Good", "Install"), text("Gone", "Install")]
    );
    let item = screen
        .addons_view(screen.focus.as_ref().unwrap())
        .rows
        .row_data(0)
        .unwrap();
    assert!(item.community && !item.stremio && !item.add);
    screen.act(Action::Ok);
    assert_eq!(shown(&screen)[0], text("Good", "installing…"));
    screen.act(Action::Down);
    screen.act(Action::Ok);
    assert_eq!(
        shown(&screen)[1],
        text("Gone", "Install"),
        "one install at a time"
    );
    wait(&mut screen);
    assert_eq!(shown(&screen), [text("Gone", "Install")]);
    assert_eq!((screen.stremio.len(), screen.stremio.name(0)), (1, "Good"));
    assert!(screen.take_stremio_changed(), "Home loads its rows again");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn an_addon_whose_manifest_does_not_answer_stays_on_the_page() {
    let (mut screen, dir) = on_browse_row("gone");
    screen.stremio.catalog = serve();
    screen.act(Action::Ok);
    wait(&mut screen);
    screen.act(Action::Down);
    screen.act(Action::Ok);
    assert_eq!(shown(&screen)[1], text("Gone", "installing…"));
    wait(&mut screen);
    assert_eq!(
        shown(&screen),
        [text("Good", "Install"), text("Gone", "Install")]
    );
    assert_eq!(screen.stremio.len(), 0);
    fs::remove_dir_all(dir).unwrap();
}
