// SPDX-License-Identifier: GPL-3.0-only
//! The channel list (Chat Master D-305): the enabled add-ons' channels with their numbers and
//! groups, then the test items in group `Test`, numbered from 901, sorted by number.

use std::collections::BTreeSet;

use crate::addons::LoadedAddons;
use crate::log;
use crate::store::Store;
use crate::test_media::{TestItem, TestSource};

/// The group of the test items.
pub const TEST_GROUP: &str = "Test";

/// The first number of the test items.
const FIRST_TEST_NUMBER: u32 = 901;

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
    /// The add-on it comes from; `None` for a test item.
    pub addon: Option<String>,
    /// What the player plays.
    pub source: TestSource,
}

/// The channels of the enabled add-ons in `addons` and the test items `tests`, sorted by
/// number, and writes `channels ready (<count>)`. A channel keeps the number of its
/// manifest when it is free; one without a number, or whose number is taken, gets the next
/// number after the highest (a taken one writes `warning: channel "<name>": number <n> is
/// taken, now <m>`); the test items get the free numbers from 901.
#[must_use]
pub fn channel_list(
    tests: Vec<TestItem>,
    addons: &LoadedAddons,
    store: Option<&Store>,
) -> Vec<Channel> {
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
    let mut channels: Vec<Channel> = (numbered.into_iter())
        .map(|(number, channel)| Channel {
            number,
            name: channel.item.title,
            group: channel.group,
            favourite: false,
            addon: Some(channel.addon),
            source: channel.item.source,
        })
        .collect();
    let mut next = FIRST_TEST_NUMBER;
    for item in tests {
        channels.push(Channel {
            number: free(&mut taken, &mut next),
            name: item.title,
            group: TEST_GROUP.to_owned(),
            favourite: false,
            addon: None,
            source: item.source,
        });
    }
    channels.sort_by_key(|channel| channel.number);
    log::info(&format!("channels ready ({})", channels.len()));
    channels
}

/// The first number from `next` not in `taken`, which it then takes; `next` moves past it.
fn free(taken: &mut BTreeSet<u32>, next: &mut u32) -> u32 {
    while !taken.insert(*next) {
        *next += 1;
    }
    *next += 1;
    *next - 1
}
