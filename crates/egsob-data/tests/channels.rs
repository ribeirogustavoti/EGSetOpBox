// SPDX-License-Identifier: GPL-3.0-only
//! The channels and groups tables follow the add-ons' channels (Chat Master D-306).

use egsob_data::{AddonEntry, Addons, ChannelEntry, Channels, DataError, Database};

fn channel<'s>(name: &'s str, number: Option<u32>, group: &'s str) -> ChannelEntry<'s> {
    ChannelEntry {
        addon: "a.news",
        name,
        number,
        group,
        source: "youtube:@example",
    }
}

/// A database whose add-ons table knows `a.news`.
fn database() -> Result<Database, DataError> {
    let database = Database::open_in_memory()?;
    let addon = AddonEntry {
        id: "a.news",
        name: "News",
        version: "1.0.0",
    };
    Addons::new(&database).sync(&[addon])?;
    Ok(database)
}

#[test]
fn new_channels_are_not_favourites_and_unknown_ones_read_as_none() {
    let database = database().unwrap();
    let channels = Channels::new(&database);
    channels.sync(&[channel("One", Some(1), "News")]).unwrap();
    assert_eq!(channels.favourite("a.news", "One").unwrap(), Some(false));
    assert_eq!(channels.favourite("a.news", "Two").unwrap(), None);
    assert_eq!(channels.favourite("b.other", "One").unwrap(), None);
}

#[test]
fn a_sync_keeps_favourites_swaps_numbers_and_removes_channels_no_longer_shipped() {
    let database = database().unwrap();
    let channels = Channels::new(&database);
    let first = [
        channel("One", Some(1), "News"),
        channel("Two", Some(2), "Sport"),
    ];
    channels.sync(&first).unwrap();
    channels.set_favourite("a.news", "One", true).unwrap();
    let swapped = [
        channel("One", Some(2), "News"),
        channel("Three", None, "News"),
    ];
    channels.sync(&swapped).unwrap();
    assert_eq!(channels.favourite("a.news", "One").unwrap(), Some(true));
    assert_eq!(channels.favourite("a.news", "Two").unwrap(), None);
    assert_eq!(channels.favourite("a.news", "Three").unwrap(), Some(false));
    channels.set_favourite("a.news", "One", false).unwrap();
    assert_eq!(channels.favourite("a.news", "One").unwrap(), Some(false));
}

#[test]
fn a_channel_of_an_unknown_addon_fails_the_whole_sync() {
    let database = database().unwrap();
    let channels = Channels::new(&database);
    channels.sync(&[channel("One", Some(1), "News")]).unwrap();
    let stray = ChannelEntry {
        addon: "b.unknown",
        ..channel("Stray", Some(3), "News")
    };
    assert!(channels.sync(&[stray]).is_err());
    assert_eq!(channels.favourite("a.news", "One").unwrap(), Some(false));
}
