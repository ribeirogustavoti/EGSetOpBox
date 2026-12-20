// SPDX-License-Identifier: GPL-3.0-only
//! What the overlay shows of a film and of a live item, and a live channel's
//! programmes.

use super::{add_programmes, hue, view};
use crate::osd::content;
use crate::ui::ChannelRow;

#[test]
fn a_film_has_its_tile_its_times_and_its_progress() {
    let film = view("Big Buck Bunny", content(Some(150.0), Some(600.0)), false);
    assert!(film.visible);
    assert_eq!(film.title, "Big Buck Bunny");
    assert_eq!(film.initials, "BB");
    assert_eq!(film.hue, hue("Big Buck Bunny"));
    assert!(!film.live);
    assert!(!film.paused);
    assert_eq!(film.time, "2:30 / 10:00");
    assert!((film.progress - 0.25).abs() < 1e-6);
    assert_eq!((film.programmes.as_str(), film.until.as_str()), ("", ""));
}

#[test]
fn a_paused_film_says_so() {
    let film = view("Big Buck Bunny", content(Some(150.0), Some(600.0)), true);
    assert!(film.paused);
    assert_eq!(film.time, "2:30 / 10:00");
}

#[test]
fn a_live_item_has_its_tile_and_no_times() {
    let live = view("La Une", content(Some(150.0), None), false);
    assert!(live.visible);
    assert!(live.live);
    assert_eq!(
        (live.title.as_str(), live.initials.as_str()),
        ("La Une", "LU")
    );
    assert_eq!(live.time, "");
    assert!(live.progress.abs() < 1e-6);
    assert_eq!((live.programmes.as_str(), live.until.as_str()), ("", ""));
}

#[test]
fn a_live_channel_has_the_programmes_of_its_row_and_keeps_its_title() {
    let mut live = view("La Une", content(None, None), false);
    let row = ChannelRow {
        name: "Another name".into(),
        programmes: "JT 13h  ·  next: Questions à la Une".into(),
        until: "until 13:45".into(),
        progress: 0.25,
        ..ChannelRow::default()
    };
    add_programmes(&mut live, row);
    assert_eq!(live.programmes, "JT 13h  ·  next: Questions à la Une");
    assert_eq!(live.until, "until 13:45");
    assert!((live.progress - 0.25).abs() < 1e-6);
    assert_eq!(
        (live.title.as_str(), live.initials.as_str()),
        ("La Une", "LU")
    );
    assert!(live.live);
}

#[test]
fn a_live_channel_without_a_guide_has_no_programme_and_no_end() {
    let mut live = view("La Une", content(None, None), false);
    add_programmes(&mut live, ChannelRow::default());
    assert_eq!((live.programmes.as_str(), live.until.as_str()), ("", ""));
    assert!(live.progress.abs() < 1e-6);
}
