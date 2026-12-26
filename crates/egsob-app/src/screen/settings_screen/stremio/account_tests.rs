// SPDX-License-Identifier: GPL-3.0-only
//! The Stremio account's row (Chat Master D-483): signed in, OK asks before signing out. No
//! test reaches Stremio.

use std::fs;
use std::path::PathBuf;

use egsob_core::{Action, LoadedAddons, STREMIO_EMAIL, STREMIO_KEY, Store, stremio_account};
use slint::Model;

use crate::logging::Logging;
use crate::screen::settings_screen::SettingsScreen;

/// No server listens there.
const NO_API: &str = "http://127.0.0.1:1";

/// The open Add-ons section with no add-on, its focus on the account's row, and its folder.
fn on_account_row(name: &str) -> (SettingsScreen, PathBuf) {
    let dir = std::env::temp_dir().join(format!("egsob-app-account-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("addons")).unwrap();
    let store = Store::open_in(&dir).unwrap();
    let addons = LoadedAddons::load(&dir.join("addons"), Some(&store));
    let mut screen = SettingsScreen::new(Ok(store), Logging::init(), addons);
    screen.stremio.api = NO_API.to_owned();
    screen.open_addons();
    screen.act(Action::Up);
    assert_eq!(screen.focus.as_ref().unwrap().row(), Some(0));
    (screen, dir)
}

/// What the account's row reads.
fn account_state(screen: &SettingsScreen) -> String {
    let view = screen.addons_view(screen.focus.as_ref().unwrap());
    let row = view.rows.row_data(0).unwrap();
    assert_eq!((row.add, row.name.as_str()), (true, "Stremio account"));
    row.state.into()
}

#[test]
fn signed_out_the_row_reads_sign_in_and_ok_does_nothing() {
    let (mut screen, dir) = on_account_row("signed-out");
    assert_eq!(account_state(&screen), "Sign in");
    screen.act(Action::Ok);
    assert_eq!(account_state(&screen), "Sign in");
    assert!(!screen.is_typing());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn signed_in_ok_asks_then_signs_out_and_a_move_cancels() {
    let (mut screen, dir) = on_account_row("sign-out");
    let store = screen.store.as_ref().unwrap();
    store.set_secret(STREMIO_KEY, "k1").unwrap();
    store.set_secret(STREMIO_EMAIL, "a@example.org").unwrap();
    screen.stremio.account = stremio_account(store);
    assert_eq!(account_state(&screen), "a@example.org · 0 add-ons");
    screen.act(Action::Ok);
    assert_eq!(account_state(&screen), "Sign out? Press OK again");
    screen.act(Action::Down);
    screen.act(Action::Up);
    assert_eq!(account_state(&screen), "a@example.org · 0 add-ons");
    screen.act(Action::Ok);
    screen.act(Action::Ok);
    assert_eq!(account_state(&screen), "Sign in");
    assert_eq!(stremio_account(screen.store.as_ref().unwrap()), None);
    fs::remove_dir_all(dir).unwrap();
}
