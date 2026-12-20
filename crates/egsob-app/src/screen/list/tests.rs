// SPDX-License-Identifier: GPL-3.0-only
//! The focus and the scroll of a list.

use super::ListFocus;

/// The rows on screen in these tests.
const ROWS: usize = 8;

#[test]
fn starts_on_the_first_item() {
    let list = ListFocus::new(20, ROWS);
    assert_eq!((list.focus(), list.top()), (0, 0));
}

#[test]
fn stops_at_both_ends() {
    let mut list = ListFocus::new(3, ROWS);
    list.step(-1);
    assert_eq!(list.focus(), 0);
    list.step(5);
    assert_eq!(list.focus(), 2);
}

#[test]
fn scrolls_to_keep_the_focus_on_screen() {
    for rows in [6, ROWS] {
        let mut list = ListFocus::new(20, rows);
        list.set(rows - 1);
        assert_eq!((list.focus(), list.top()), (rows - 1, 0));
        list.step(1);
        assert_eq!((list.focus(), list.top()), (rows, 1));
        list.set(0);
        assert_eq!((list.focus(), list.top()), (0, 0));
    }
}

#[test]
fn an_empty_list_has_its_focus_on_zero() {
    let mut list = ListFocus::new(0, ROWS);
    list.step(1);
    list.set(4);
    assert_eq!(list.focus(), 0);
}
