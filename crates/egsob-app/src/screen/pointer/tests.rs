// SPDX-License-Identifier: GPL-3.0-only
//! Pointer hiding, with fake time.

use std::time::{Duration, Instant};

use super::{POINTER_TIME, Pointer};

#[test]
fn a_pointer_that_never_moved_is_not_hidden() {
    let mut pointer = Pointer::default();
    assert!(!pointer.take_hide(Instant::now() + POINTER_TIME));
}

#[test]
fn hides_once_three_seconds_after_the_last_move() {
    let start = Instant::now();
    let mut pointer = Pointer::default();
    pointer.moved(start);
    pointer.moved(start + Duration::from_secs(2));
    assert!(!pointer.take_hide(start + POINTER_TIME));
    assert!(pointer.take_hide(start + Duration::from_secs(5)));
    assert!(!pointer.take_hide(start + Duration::from_secs(9)));
}
