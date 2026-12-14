// SPDX-License-Identifier: GPL-3.0-only
//! Home's focus: the menu, the rows and their scroll.

use super::{Entry, HomeFocus, Picked};

fn home(lengths: &[usize]) -> HomeFocus {
    let mut home = HomeFocus::default();
    home.set_rows(lengths.to_vec());
    home
}

#[test]
fn the_focus_starts_on_the_first_poster_or_in_the_menu_without_rows() {
    assert_eq!(home(&[3, 2]).ok(), Picked::Poster { row: 0, column: 0 });
    let empty = home(&[]);
    assert_eq!(empty.ok(), Picked::Entry(Entry::Home));
    assert_eq!(empty.menu(), (0, true));
}

#[test]
fn right_scrolls_a_row_and_stops_at_its_end() {
    let mut home = home(&[8]);
    for _ in 0..6 {
        home.side(1);
    }
    assert_eq!(home.position(), (0, 6, 0));
    assert_eq!(home.first(0), 1);
    home.side(1);
    home.side(1);
    assert_eq!(home.position(), (0, 7, 0));
    assert_eq!(home.first(0), 2);
    for _ in 0..7 {
        home.side(-1);
    }
    assert_eq!((home.position(), home.first(0)), ((0, 0, 0), 0));
}

#[test]
fn left_at_a_row_start_goes_to_the_menu_and_right_comes_back() {
    let mut home = home(&[3]);
    home.side(1);
    home.side(-1);
    home.side(-1);
    assert_eq!(home.menu(), (0, true));
    home.down(1);
    assert_eq!(home.ok(), Picked::Entry(Entry::LiveTv));
    home.down(9);
    assert_eq!(home.ok(), Picked::Entry(Entry::Settings));
    home.side(1);
    assert_eq!(home.ok(), Picked::Poster { row: 0, column: 0 });
}

#[test]
fn rows_keep_their_poster_and_scroll_two_on_screen() {
    let mut home = home(&[4, 4, 4]);
    home.side(1);
    home.down(1);
    assert_eq!(home.position(), (1, 0, 0));
    home.down(1);
    assert_eq!(home.position(), (2, 0, 1));
    home.down(-2);
    assert_eq!(home.position(), (0, 1, 0));
}

#[test]
fn new_rows_put_the_focus_back_on_the_first_poster() {
    let mut home = home(&[4, 4]);
    home.down(1);
    home.side(1);
    home.set_rows(vec![4, 4]);
    assert_eq!(home.position(), (1, 1, 0));
    home.set_rows(vec![5]);
    assert_eq!(home.position(), (0, 0, 0));
    home.side(-1);
    home.focus_rows();
    assert_eq!(home.menu(), (0, false));
}

#[test]
fn rows_that_grow_keep_the_focus() {
    let mut home = home(&[6, 2]);
    home.down(1);
    home.side(1);
    home.set_rows(vec![6, 6, 6, 1]);
    assert_eq!(home.position(), (1, 1, 0));
    home.down(2);
    assert_eq!(home.position(), (3, 0, 2));
    home.set_rows(vec![6, 6]);
    assert_eq!(home.position(), (0, 0, 0));
}
