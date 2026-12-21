// SPDX-License-Identifier: GPL-3.0-only
//! The channel list (Chat Master D-305, D-306): the enabled add-ons' channels with their
//! numbers, groups and favourites, sorted by number.

use std::collections::BTreeSet;

use egsob_data::ChannelEntry;

use crate::addons::{AddonChannel, LoadedAddons};
use crate::log;
use crate::store::Store;
use crate::test_media::TestSource;

/// One channel on the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Channel {
    /// Its number, unique on the list.
    pub number: u32,
    /// Its name.
    pub name: String,
    /// Its group, e.g. `News`.
    pub group: String,
    /// Whether the viewer marked it as a favourite (D-308).
    pub favourite: bool,
    /// The add-on it comes from.
    pub addon: String,
    /// What the player plays.
    pub source: TestSource,
}

/// The channels of the enabled add-ons in `addons`, sorted by number, and writes `channels ready (<count>)`. A channel keeps the number of its
/// manifest when it is free; one without a number, or whose number is taken, gets the next
/// number after the highest (a taken one writes `warning: channel "<name>": number <n> is
/// taken, now <m>`). With `store`, its
/// channels table follows every add-on's channels (a disabled add-on's without a number)
/// and gives the favourites; without it nothing is a favourite.
#[must_use]
pub fn channel_list(addons: &LoadedAddons, store: Option<&Store>) -> Vec<Channel> {
    let mut taken = BTreeSet::new();
    let mut numbered = Vec::new();
    let mut waiting = Vec::new();
    for channel in addons.addon_channels(store) {
        match channel.number {
            Some(number) if taken.insert(number) => numbered.push((number, channel)),
            _ => waiting.push(channel),
        }
    }
    let mut next = taken.last().map_or(1, |highest| highest + 1);
    for channel in waiting {
        let number = free(&mut taken, &mut next);
        if let Some(wanted) = channel.number {
            let name = &channel.item.title;
            log::warn(&format!(
                "channel \"{name}\": number {wanted} is taken, now {number}"
            ));
        }
        numbered.push((number, channel));
    }
    if let Some(store) = store {
        sync(store, addons, &numbered);
    }
    let mut channels: Vec<Channel> = (numbered.into_iter())
        .map(|(number, channel)| listed(number, channel, store))
        .collect();
    channels.sort_by_key(|channel| channel.number);
    log::info(&format!("channels ready ({})", channels.len()));
    channels
}

/// The add-on channel `channel` on the list as number `number`, a favourite when `store`
/// says so.
fn listed(number: u32, channel: AddonChannel, store: Option<&Store>) -> Channel {
    let favourite = store.is_some_and(|store| {
        matches!(
            store.favourite(&channel.addon, &channel.item.title),
            Ok(Some(true))
        )
    });
    Channel {
        number,
        name: channel.item.title,
        group: channel.group,
        favourite,
        addon: channel.addon,
        source: channel.item.source,
    }
}

/// Records every add-on's channels in the store's channels table, with the numbers of the
/// listed ones.
fn sync(store: &Store, addons: &LoadedAddons, numbered: &[(u32, AddonChannel)]) {
    let all = addons.addon_channels(None);
    let sources: Vec<String> = all
        .iter()
        .map(|channel| source(&channel.item.source))
        .collect();
    let shipped: Vec<ChannelEntry<'_>> = (all.iter().zip(&sources))
        .map(|(channel, source)| ChannelEntry {
            addon: &channel.addon,
            name: &channel.item.title,
            number: (numbered.iter())
                .find(|(_, listed)| {
                    listed.addon == channel.addon && listed.item.title == channel.item.title
                })
                .map(|(number, _)| *number),
            group: &channel.group,
            source,
        })
        .collect();
    if let Err(error) = store.sync_channels(&shipped) {
        log::error(&format!("channels: {error}"));
    }
}

/// How the channels table writes `source`.
fn source(source: &TestSource) -> String {
    match source {
        TestSource::Url(url) => format!("url:{url}"),
        TestSource::YouTube(handle) => format!("youtube:{handle}"),
        TestSource::Script(script) => format!("resolve:{}", script.call.function),
        TestSource::Widevine(stream) => format!("widevine:{}", stream.manifest),
        TestSource::Video(id) => format!("video:{id}"),
        TestSource::Torrent(torrent) => format!("torrent:{}", torrent.info_hash),
    }
}

/// The first number from `next` not in `taken`, which it then takes; `next` moves past it.
fn free(taken: &mut BTreeSet<u32>, next: &mut u32) -> u32 {
    while !taken.insert(*next) {
        *next += 1;
    }
    *next += 1;
    *next - 1
}
