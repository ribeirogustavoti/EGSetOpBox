// SPDX-License-Identifier: GPL-3.0-only
//! The Sources box's lines.

use super::count;

#[test]
fn the_sources_lines_are_plural_but_for_one() {
    assert_eq!(count(4, "add-on", " on"), "4 add-ons on");
    assert_eq!(count(1, "add-on", " on"), "1 add-on on");
    assert_eq!(count(0, "channel", ""), "0 channels");
    assert_eq!(count(1, "channel", ""), "1 channel");
}
