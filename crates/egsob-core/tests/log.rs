// SPDX-License-Identifier: GPL-3.0-only
//! How long a step took, as its line says it (Chat Master D-436).

use std::time::{Duration, Instant};

use egsob_core::log::{took, took_for};

#[test]
fn times_are_seconds_with_two_decimals() {
    assert_eq!(took_for(Duration::from_millis(1234)), "in 1.23 s");
    assert_eq!(took_for(Duration::ZERO), "in 0.00 s");
    assert_eq!(took_for(Duration::from_secs(61)), "in 61.00 s");
    assert!(took(Instant::now()).starts_with("in 0."));
}
