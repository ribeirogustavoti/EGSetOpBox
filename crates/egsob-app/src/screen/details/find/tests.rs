// SPDX-License-Identifier: GPL-3.0-only
//! The details opened by the banner's `Play`.

use egsob_core::{MediaKind, Query};

use super::super::tests::{episodes, info, poster};
use super::super::{DetailsState, FINDING};

#[test]
fn play_on_the_banner_finds_a_movies_streams_once_its_details_come() {
    let (mut movie, _) = DetailsState::new(&poster(MediaKind::Movie, 7));
    movie.find_streams(None);
    let mut details = info(MediaKind::Movie, 7, &[]);
    details.stream_id = Some("tt1375666".to_owned());
    assert_eq!(
        movie.take_details(details),
        Some(Query::Streams {
            kind: MediaKind::Movie,
            id: "tt1375666".to_owned()
        })
    );
    assert_eq!(movie.message(), FINDING);
}

#[test]
fn play_on_the_banner_finds_the_streams_of_the_episode_in_progress() {
    let (mut series, _) = DetailsState::new(&poster(MediaKind::Series, 2));
    series.find_streams(Some((2, 3)));
    let mut details = info(MediaKind::Series, 2, &[1, 2]);
    details.stream_id = Some("tt0944947".to_owned());
    assert_eq!(
        series.take_details(details),
        Some(Query::Season { id: 2, number: 2 })
    );
    assert_eq!(
        series.take_season(2, 1, episodes(3)),
        None,
        "not the season"
    );
    assert_eq!(
        series.take_season(2, 2, episodes(5)),
        Some(Query::Streams {
            kind: MediaKind::Series,
            id: "tt0944947:2:3".to_owned()
        })
    );
    assert_eq!(series.episodes().1, 2);
    assert_eq!(series.seasons_focus(), (1, 0, true));
}
