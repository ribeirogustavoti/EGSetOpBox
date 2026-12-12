// SPDX-License-Identifier: GPL-3.0-only
//! A USB keyboard on the text-entry screen.

use super::{EntryOutcome, EntryScreen};

#[test]
fn typed_text_goes_in_and_enter_is_done() {
    let mut entry = EntryScreen::new("tmdb.api_key", "TMDB API key", false);
    assert_eq!(entry.typed("Ab 1"), EntryOutcome::Stay);
    assert_eq!(entry.typed("x"), EntryOutcome::Stay);
    assert_eq!(entry.typed("\u{8}"), EntryOutcome::Stay);
    assert_eq!(entry.typed("\n"), EntryOutcome::Done("Ab 1".to_owned()));
}

#[test]
fn escape_cancels_and_other_keys_do_nothing() {
    let mut entry = EntryScreen::new("tmdb.api_key", "TMDB API key", false);
    assert_eq!(entry.typed("\u{f704}\u{10}\t"), EntryOutcome::Stay);
    assert_eq!(entry.typed("\n"), EntryOutcome::Cancel);
    let mut entry = EntryScreen::new("tmdb.api_key", "TMDB API key", false);
    entry.typed("k");
    assert_eq!(entry.typed("\u{1b}"), EntryOutcome::Cancel);
}
