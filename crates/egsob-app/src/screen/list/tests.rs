// SPDX-License-Identifier: GPL-3.0-only
//! Test-list focus and scroll.

use super::{ListFocus, ROWS};

#[test]
fn starts_on_the_first_item() {
    let list = ListFocus::new(20);
    assert_eq!((list.focus(), list.top()), (0, 0));
}

#[test]
fn stops_at_both_ends() {
    let mut list = ListFocus::new(3);
    list.step(-1);
    assert_eq!(list.focus(), 0);
    list.step(5);
    assert_eq!(list.focus(), 2);
}

#[test]
fn scrolls_to_keep_the_focus_on_screen() {
    let mut list = ListFocus::new(20);
    list.step(ROWS.cast_signed());
    assert_eq!((list.focus(), list.top()), (ROWS, 1));
    list.set(0);
    assert_eq!((list.focus(), list.top()), (0, 0));
}

#[test]
fn an_empty_list_has_its_focus_on_zero() {
    let mut list = ListFocus::new(0);
    list.step(1);
    list.set(4);
    assert_eq!(list.focus(), 0);
}
