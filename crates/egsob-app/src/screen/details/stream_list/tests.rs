// SPDX-License-Identifier: GPL-3.0-only
use egsob_core::{Action, StreamChoice};

use super::StreamList;

fn stream(addon: &str, title: &str) -> StreamChoice {
    StreamChoice {
        addon: addon.to_owned(),
        name: addon.to_owned(),
        title: title.to_owned(),
        source: None,
    }
}

fn titles(list: &StreamList) -> Vec<&str> {
    list.shown().map(|stream| stream.title.as_str()).collect()
}

fn list() -> StreamList {
    StreamList::new(vec![
        stream("Torrentio", "a"),
        stream("Torrentio", "b"),
        stream("Lite", "c"),
        stream("Torrentio", "d"),
    ])
}

#[test]
fn all_streams_show_first_in_their_order() {
    let list = list();
    assert_eq!(list.filter(), "‹ All ›");
    assert_eq!(titles(&list), ["a", "b", "c", "d"]);
    assert_eq!(list.focused().map(|s| s.title.as_str()), Some("a"));
}

#[test]
fn right_and_left_go_through_the_add_ons_and_stop_at_the_ends() {
    let mut list = list();
    list.act(Action::Left);
    assert_eq!(list.filter(), "‹ All ›");
    list.act(Action::Right);
    assert_eq!(
        (list.filter().as_str(), titles(&list)),
        ("‹ Torrentio ›", vec!["a", "b", "d"])
    );
    list.act(Action::Right);
    list.act(Action::Right);
    assert_eq!(
        (list.filter().as_str(), titles(&list)),
        ("‹ Lite ›", vec!["c"])
    );
    list.act(Action::Left);
    list.act(Action::Left);
    assert_eq!(list.filter(), "‹ All ›");
}

#[test]
fn a_new_filter_focuses_its_first_stream() {
    let mut list = list();
    list.act(Action::Down);
    list.act(Action::Down);
    assert_eq!(list.focused().map(|s| s.title.as_str()), Some("c"));
    list.act(Action::Right);
    assert_eq!(list.at(), 0);
    list.act(Action::Down);
    list.act(Action::Down);
    list.act(Action::Down);
    assert_eq!(list.focused().map(|s| s.title.as_str()), Some("d"));
}
