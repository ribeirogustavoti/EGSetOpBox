// SPDX-License-Identifier: GPL-3.0-only
//! The add-ons table follows the shipped add-ons (Chat Master D-286).

use egsob_data::{AddonEntry, Addons, Database};

fn entry<'s>(id: &'s str, version: &'s str) -> AddonEntry<'s> {
    AddonEntry {
        id,
        name: "Name",
        version,
    }
}

#[test]
fn new_addons_are_enabled_and_unknown_ones_read_as_none() {
    let database = Database::open_in_memory().unwrap();
    let addons = Addons::new(&database);
    addons.sync(&[entry("test.hls", "1.0.0")]).unwrap();
    assert_eq!(addons.enabled("test.hls").unwrap(), Some(true));
    assert_eq!(addons.enabled("other").unwrap(), None);
}

#[test]
fn a_sync_keeps_the_flag_and_removes_addons_no_longer_shipped() {
    let database = Database::open_in_memory().unwrap();
    let addons = Addons::new(&database);
    addons
        .sync(&[entry("a.one", "1.0.0"), entry("b.two", "1.0.0")])
        .unwrap();
    addons.set_enabled("a.one", false).unwrap();
    addons.sync(&[entry("a.one", "1.1.0")]).unwrap();
    assert_eq!(addons.enabled("a.one").unwrap(), Some(false));
    assert_eq!(addons.enabled("b.two").unwrap(), None);
    addons.set_enabled("a.one", true).unwrap();
    assert_eq!(addons.enabled("a.one").unwrap(), Some(true));
}
