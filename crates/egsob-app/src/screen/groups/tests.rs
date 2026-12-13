// SPDX-License-Identifier: GPL-3.0-only
//! The group shown, the channels in it and zapping within it.

use egsob_core::{Channel, TEST_GROUP, TestSource};

use super::{ALL_CHANNELS, FAVOURITES, Groups};

fn channel(number: u32, group: &str, favourite: bool) -> Channel {
    Channel {
        number,
        name: format!("Channel {number}"),
        group: group.to_owned(),
        favourite,
        addon: None,
        source: TestSource::Url(format!("/srv/{number}.mp4")),
    }
}

fn channels() -> Vec<Channel> {
    vec![
        channel(1, "News", false),
        channel(2, "News", true),
        channel(4, "Belgique", true),
        channel(901, TEST_GROUP, false),
    ]
}

#[test]
fn left_and_right_cycle_all_favourites_and_the_groups_by_number() {
    let channels = channels();
    let mut groups = Groups::default();
    let mut names = Vec::new();
    for _ in 0..6 {
        names.push(groups.name().to_owned());
        groups.step(&channels, 1);
    }
    assert_eq!(
        names,
        [
            ALL_CHANNELS,
            FAVOURITES,
            "News",
            "Belgique",
            TEST_GROUP,
            ALL_CHANNELS
        ]
    );
    assert_eq!(groups.name(), FAVOURITES);
    groups.step(&channels, -2);
    assert_eq!(groups.name(), TEST_GROUP);
}

#[test]
fn each_group_shows_its_channels_and_favourites_the_starred_ones() {
    let channels = channels();
    let mut groups = Groups::default();
    assert_eq!(groups.visible(&channels), [0, 1, 2, 3]);
    groups.step(&channels, 1);
    assert_eq!(groups.visible(&channels), [1, 2]);
    groups.step(&channels, 1);
    assert_eq!(groups.visible(&channels), [0, 1]);
    assert_eq!(groups.visible(&[]), Vec::<usize>::new());
}

#[test]
fn zapping_wraps_within_the_group_shown() {
    let channels = channels();
    let mut groups = Groups::default();
    groups.step(&channels, 2);
    assert_eq!(groups.zap(&channels, 0, 1), Some(1));
    assert_eq!(groups.zap(&channels, 1, 1), Some(0));
    assert_eq!(groups.zap(&channels, 0, -1), Some(1));
    assert_eq!(groups.zap(&channels, 3, 1), None);
    assert_eq!(Groups::default().zap(&channels, 3, 1), Some(0));
}
