// SPDX-License-Identifier: GPL-3.0-only
//! Which channel the Previous channel key goes back to.

use super::Zapped;

#[test]
fn the_channel_before_is_kept() {
    let mut zapped = Zapped::default();
    assert_eq!(zapped.previous(), None);
    zapped.played(3);
    assert_eq!(zapped.previous(), None);
    zapped.played(7);
    assert_eq!(zapped.previous(), Some(3));
    // The same channel again, after an error, keeps the one before.
    zapped.played(7);
    assert_eq!(zapped.previous(), Some(3));
    // Going back swaps them.
    zapped.played(3);
    assert_eq!(zapped.previous(), Some(7));
}
