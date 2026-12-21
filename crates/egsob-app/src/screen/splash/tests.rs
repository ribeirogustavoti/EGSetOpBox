// SPDX-License-Identifier: GPL-3.0-only
//! What the splash says of the item loading.

use super::{hue, view};

#[test]
fn the_item_loading_has_its_title_and_its_tile() {
    let splash = view("Jovem Pan News", false);
    assert_eq!(splash.title, "Jovem Pan News");
    assert_eq!(splash.initials, "JP");
    assert_eq!(splash.hue, hue("Jovem Pan News"));
    assert!(!splash.waits_for_clock);
}

#[test]
fn a_protected_channel_can_wait_for_the_clock() {
    assert!(view("La Une", true).waits_for_clock);
}
