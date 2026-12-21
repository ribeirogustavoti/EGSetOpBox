// SPDX-License-Identifier: GPL-3.0-only
//! Waiting for the clock, with stand-ins for `timedatectl`.

use std::cell::Cell;
use std::time::Duration;

use super::synchronised_after;

#[test]
fn it_asks_until_the_answer_is_yes() {
    let asked = Cell::new(0);
    let ask = || {
        asked.set(asked.get() + 1);
        Ok(if asked.get() < 3 { "no\n" } else { "yes\n" }.to_owned())
    };
    assert_eq!(synchronised_after(ask, Duration::ZERO), Ok(()));
    assert_eq!(asked.get(), 3);
}

#[test]
fn a_failure_to_ask_gives_the_reason() {
    let ask = || Err("timedatectl: not found".to_owned());
    assert_eq!(
        synchronised_after(ask, Duration::ZERO),
        Err("timedatectl: not found".to_owned())
    );
}
