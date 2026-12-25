// SPDX-License-Identifier: GPL-3.0-only
//! The Stremio account's add-ons in the store (Chat Master D-483).

use egsob_data::{DataError, Database, StremioAddons};

const A: &str = "https://a.example/manifest.json";
const B: &str = "https://b.example/manifest.json";
const C: &str = "https://c.example/manifest.json";
const BOX: &str = "https://box.example/manifest.json";

/// Each listed add-on as (name, on, from the account).
fn rows(addons: StremioAddons<'_>) -> Result<Vec<(String, bool, bool)>, DataError> {
    Ok((addons.list()?.into_iter())
        .map(|entry| (entry.name, entry.enabled, entry.from_account))
        .collect())
}

fn row(name: &str, enabled: bool, from_account: bool) -> (String, bool, bool) {
    (name.to_owned(), enabled, from_account)
}

/// The id of the listed add-on at `url`, if any.
fn id_of(addons: StremioAddons<'_>, url: &str) -> Result<Option<i64>, DataError> {
    let list = addons.list()?;
    Ok(list
        .iter()
        .find(|entry| entry.url == url)
        .map(|entry| entry.id))
}

#[test]
fn the_accounts_addons_come_first_in_the_accounts_order() {
    let database = Database::open_in_memory().unwrap();
    let addons = StremioAddons::new(&database);
    addons.add(BOX, "Box").unwrap();
    addons.mirror(&[(B, "B"), (A, "A")]).unwrap();
    assert_eq!(
        rows(addons).unwrap(),
        [
            row("B", true, true),
            row("A", true, true),
            row("Box", true, false)
        ]
    );
}

#[test]
fn a_mirror_keeps_flags_renames_and_drops_what_the_account_lost() {
    let database = Database::open_in_memory().unwrap();
    let addons = StremioAddons::new(&database);
    addons.mirror(&[(A, "A"), (B, "B")]).unwrap();
    addons
        .set_enabled(id_of(addons, A).unwrap().unwrap(), false)
        .unwrap();
    addons.mirror(&[(C, "C"), (A, "A2")]).unwrap();
    assert_eq!(
        rows(addons).unwrap(),
        [row("C", true, true), row("A2", false, true)]
    );
    addons.mirror(&[]).unwrap();
    assert_eq!(rows(addons).unwrap(), []);
}

#[test]
fn the_boxs_address_in_the_account_becomes_the_accounts() {
    let database = Database::open_in_memory().unwrap();
    let addons = StremioAddons::new(&database);
    addons.add(BOX, "Box").unwrap();
    addons.add(A, "A").unwrap();
    addons
        .set_enabled(id_of(addons, BOX).unwrap().unwrap(), false)
        .unwrap();
    addons.mirror(&[(BOX, "Box2")]).unwrap();
    assert_eq!(
        rows(addons).unwrap(),
        [row("Box2", false, true), row("A", true, false)]
    );
    assert_eq!(addons.list().unwrap().len(), 2);
}

#[test]
fn a_removed_account_addon_stays_hidden_until_added_again() {
    let database = Database::open_in_memory().unwrap();
    let addons = StremioAddons::new(&database);
    addons.mirror(&[(A, "A"), (B, "B")]).unwrap();
    addons.remove(id_of(addons, A).unwrap().unwrap()).unwrap();
    assert_eq!(rows(addons).unwrap(), [row("B", true, true)]);
    addons.mirror(&[(A, "A"), (B, "B")]).unwrap();
    assert_eq!(rows(addons).unwrap(), [row("B", true, true)]);
    addons.add(A, "A").unwrap();
    assert_eq!(
        rows(addons).unwrap(),
        [row("A", true, true), row("B", true, true)]
    );
}

#[test]
fn a_box_addon_is_not_from_the_account_and_is_removed() {
    let database = Database::open_in_memory().unwrap();
    let addons = StremioAddons::new(&database);
    addons.add(BOX, "Box").unwrap();
    assert!(!addons.list().unwrap()[0].from_account);
    addons.remove(id_of(addons, BOX).unwrap().unwrap()).unwrap();
    assert_eq!(rows(addons).unwrap(), []);
    addons.mirror(&[(A, "A")]).unwrap();
    addons.add(BOX, "Box").unwrap();
    assert_eq!(
        rows(addons).unwrap(),
        [row("A", true, true), row("Box", true, false)]
    );
}
