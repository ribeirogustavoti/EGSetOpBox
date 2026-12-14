// SPDX-License-Identifier: GPL-3.0-only
//! The Stremio add-ons typed in Settings (Chat Master D-332, D-336).

use egsob_data::{DataError, Database, StremioAddons, StremioEntry};

fn names(addons: StremioAddons<'_>) -> Result<Vec<(String, bool)>, DataError> {
    Ok((addons.list()?.into_iter())
        .map(|entry| (entry.name, entry.enabled))
        .collect())
}

#[test]
fn added_addons_are_on_and_listed_in_order() {
    let database = Database::open_in_memory().unwrap();
    let addons = StremioAddons::new(&database);
    assert_eq!(addons.list().unwrap(), Vec::<StremioEntry>::new());
    addons.add("https://a.example/manifest.json", "A").unwrap();
    addons.add("https://b.example/manifest.json", "B").unwrap();
    assert_eq!(
        names(addons).unwrap(),
        [("A".to_owned(), true), ("B".to_owned(), true)]
    );
    let first = &addons.list().unwrap()[0];
    assert_eq!(first.url, "https://a.example/manifest.json");
}

#[test]
fn a_known_url_keeps_its_place_and_flag_and_gets_the_new_name() {
    let database = Database::open_in_memory().unwrap();
    let addons = StremioAddons::new(&database);
    addons.add("https://a.example/manifest.json", "A").unwrap();
    addons.add("https://b.example/manifest.json", "B").unwrap();
    let id = addons.list().unwrap()[0].id;
    addons.set_enabled(id, false).unwrap();
    addons.add("https://a.example/manifest.json", "A2").unwrap();
    assert_eq!(
        names(addons).unwrap(),
        [("A2".to_owned(), false), ("B".to_owned(), true)]
    );
}

#[test]
fn a_removed_addon_is_gone_and_a_new_one_goes_last() {
    let database = Database::open_in_memory().unwrap();
    let addons = StremioAddons::new(&database);
    addons.add("https://a.example/manifest.json", "A").unwrap();
    addons.add("https://b.example/manifest.json", "B").unwrap();
    addons.remove(addons.list().unwrap()[1].id).unwrap();
    addons.add("https://c.example/manifest.json", "C").unwrap();
    assert_eq!(
        names(addons).unwrap(),
        [("A".to_owned(), true), ("C".to_owned(), true)]
    );
    addons.remove(999).unwrap();
}
