// SPDX-License-Identifier: GPL-3.0-only
//! The TV is woken once; after its standby the box stays quiet until a key comes.

use super::{Announce, Tv};

#[test]
fn the_tv_is_woken_only_the_first_time() {
    let mut tv = Tv::default();
    assert_eq!(tv.claimed(), Announce::Wake);
    assert_eq!(tv.claimed(), Announce::Source);
    assert_eq!(tv.claimed(), Announce::Source);
}

#[test]
fn after_standby_nothing_is_sent_until_a_key_comes() {
    let mut tv = Tv::default();
    assert_eq!(tv.claimed(), Announce::Wake);
    tv.standby();
    assert_eq!(tv.claimed(), Announce::Nothing);
    assert_eq!(tv.claimed(), Announce::Nothing);
    tv.key();
    assert_eq!(tv.claimed(), Announce::Source);
}

#[test]
fn a_standby_before_the_first_address_still_wakes_once() {
    let mut tv = Tv::default();
    tv.standby();
    assert_eq!(tv.claimed(), Announce::Wake);
    assert_eq!(tv.claimed(), Announce::Source);
}
