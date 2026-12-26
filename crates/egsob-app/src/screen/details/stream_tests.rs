// SPDX-License-Identifier: GPL-3.0-only
//! The stream list's rows and filter (Chat Master D-488).

use egsob_core::{Action, MediaKind, StreamChoice};

use super::tests::{info, poster, stream};
use super::{DetailsState, Outcome, stream_columns};

#[test]
fn a_stream_shows_up_to_three_lines_per_column() {
    let long = StreamChoice {
        addon: "Torrentio".to_owned(),
        name: "Torrentio\n4k".to_owned(),
        title: "File.mkv\n52 14 GB\nThePirateBay\nmore".to_owned(),
        source: None,
    };
    assert_eq!(
        stream_columns(&long),
        (
            "Torrentio\n4k".to_owned(),
            "File.mkv\n52 14 GB\nThePirateBay …".to_owned()
        )
    );
}

#[test]
fn the_stream_rows_scroll_four_at_a_time() {
    let (mut movie, _) = DetailsState::new(&poster(MediaKind::Movie, 7));
    let mut details = info(MediaKind::Movie, 7, &[]);
    details.stream_id = Some("tt1".to_owned());
    movie.take_details(details);
    movie.act(Action::Ok);
    movie.take_streams("tt1", vec![stream(None); 6]);
    for _ in 0..4 {
        movie.act(Action::Down);
    }
    assert_eq!(movie.streams().map(|(_, at, top)| (at, top)), Some((4, 1)));
}

#[test]
fn left_and_right_filter_the_streams_by_add_on() {
    let (mut movie, _) = DetailsState::new(&poster(MediaKind::Movie, 7));
    let mut details = info(MediaKind::Movie, 7, &[]);
    details.stream_id = Some("tt1".to_owned());
    movie.take_details(details);
    assert_eq!(movie.stream_filter(), "");
    movie.act(Action::Ok);
    let mut other = stream(Some("https://v/2.mp4"));
    other.addon = "Other".to_owned();
    movie.take_streams("tt1", vec![stream(None), other]);
    assert_eq!(movie.stream_filter(), "‹ All ›");
    movie.act(Action::Right);
    movie.act(Action::Right);
    assert_eq!(movie.stream_filter(), "‹ Other ›");
    assert_eq!(
        movie.streams().map(|(rows, at, _)| (rows.len(), at)),
        Some((1, 0))
    );
    assert!(
        matches!(movie.act(Action::Ok), Outcome::Pick(_)),
        "the filtered stream plays"
    );
}
