// SPDX-License-Identifier: GPL-3.0-only
//! Channel numbers typed with the number keys, with fake time.

use std::time::{Duration, Instant};

use super::{Digits, WAIT};

#[test]
fn a_number_is_taken_two_seconds_after_the_last_digit() {
    let start = Instant::now();
    let mut digits = Digits::default();
    assert_eq!(digits.push(1, start), None);
    assert_eq!(digits.push(2, start + Duration::from_secs(1)), None);
    assert_eq!(digits.text(start), "12");
    assert_eq!(digits.take_due(start + Duration::from_secs(2)), None);
    assert_eq!(
        digits.take_due(start + Duration::from_secs(1) + WAIT),
        Some(12)
    );
    assert_eq!(digits.take_due(start + Duration::from_secs(9)), None);
    assert_eq!(digits.text(start), "");
}

#[test]
fn the_third_digit_takes_the_number_at_once() {
    let start = Instant::now();
    let mut digits = Digits::default();
    digits.push(9, start);
    digits.push(0, start);
    assert_eq!(digits.push(1, start), Some(901));
    assert_eq!(digits.take_due(start + WAIT), None);
    digits.push(0, start);
    assert_eq!(digits.take_due(start + WAIT), Some(0));
}

#[test]
fn an_unknown_number_shows_for_two_seconds_until_a_new_digit() {
    let start = Instant::now();
    let mut digits = Digits::default();
    digits.unknown(42, start);
    assert_eq!(digits.text(start + Duration::from_secs(1)), "No channel 42");
    assert_eq!(digits.text(start + WAIT), "");
    digits.unknown(42, start);
    digits.push(5, start);
    assert_eq!(digits.text(start), "5");
}
