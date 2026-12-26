// SPDX-License-Identifier: GPL-3.0-only
//! A title's details and their focus.

use egsob_core::{
    Action, EpisodeInfo, MediaKind, Poster, Query, SeasonInfo, StreamChoice, StremioTitle,
    TestItem, TestSource, TitleDetails, Watch,
};

use super::resume::START_OVER;
use super::{
    DetailsState, FINDING, NO_STREAMS, Outcome, Play, episode_line, facts, stream_columns,
};

pub(super) fn poster(kind: MediaKind, id: u64) -> Poster {
    Poster {
        kind,
        tmdb_id: id,
        stremio: None,
        title: "Title".to_owned(),
        poster_url: None,
        image: None,
    }
}

pub(super) fn info(kind: MediaKind, id: u64, seasons: &[u32]) -> TitleDetails {
    TitleDetails {
        poster: poster(kind, id),
        year: Some(2011),
        runtime_minutes: Some(55),
        genres: vec!["Drama".to_owned(), "Action".to_owned()],
        overview: String::new(),
        backdrop: None,
        stream_id: None,
        episodes: Vec::new(),
        seasons: (seasons.iter())
            .map(|number| SeasonInfo {
                number: *number,
                name: format!("Season {number}"),
                episodes: 2,
            })
            .collect(),
    }
}

pub(super) fn episodes(count: u32) -> Vec<EpisodeInfo> {
    (1..=count)
        .map(|number| EpisodeInfo {
            number,
            name: format!("Episode {number}"),
            runtime_minutes: Some(50),
            id: None,
        })
        .collect()
}

fn stream(url: Option<&str>) -> StreamChoice {
    StreamChoice {
        addon: "Add-on".to_owned(),
        name: "Name".to_owned(),
        title: "1080p\nfile".to_owned(),
        source: url.map(|url| TestSource::Url(url.to_owned())),
    }
}

#[test]
fn a_movie_asks_its_details_and_says_no_streams_on_play() {
    let (mut movie, query) = DetailsState::new(&poster(MediaKind::Movie, 7));
    assert_eq!(
        query,
        Query::Details {
            kind: MediaKind::Movie,
            id: 7
        }
    );
    assert_eq!(movie.take_details(info(MediaKind::Movie, 8, &[])), None);
    assert_eq!(movie.info(), None, "another title's details are ignored");
    assert_eq!(movie.take_details(info(MediaKind::Movie, 7, &[])), None);
    assert_eq!(movie.act(Action::Down), Outcome::Stay);
    assert_eq!(movie.message(), "");
    movie.act(Action::Ok);
    assert_eq!(movie.message(), NO_STREAMS, "no IMDB id to ask with");
    assert_eq!(movie.act(Action::Back), Outcome::Close);
}

#[test]
fn play_asks_the_streams_and_lists_them_over_the_details() {
    let (mut movie, _) = DetailsState::new(&poster(MediaKind::Movie, 7));
    let mut details = info(MediaKind::Movie, 7, &[]);
    details.stream_id = Some("tt1".to_owned());
    movie.take_details(details);
    let asked = Query::Streams {
        kind: MediaKind::Movie,
        id: "tt1".to_owned(),
    };
    assert_eq!(movie.act(Action::Ok), Outcome::Ask(asked.clone()));
    assert_eq!((movie.message(), movie.streams()), (FINDING, None));
    movie.take_streams("tt2", vec![stream(None)]);
    assert_eq!(movie.streams(), None, "another title's streams are ignored");
    movie.take_streams("tt1", vec![stream(Some("https://v/1.mp4")), stream(None)]);
    let row = ("Name".to_owned(), "1080p\nfile".to_owned());
    assert_eq!(movie.streams(), Some((vec![row.clone(), row], 0, 0)));
    movie.act(Action::Down);
    movie.act(Action::Down);
    assert_eq!(movie.streams().map(|(_, at, _)| at), Some(1));
    assert_eq!(
        movie.act(Action::Ok),
        Outcome::Stay,
        "a torrent does not play"
    );
    movie.act(Action::Up);
    let item = TestItem {
        title: "Title".to_owned(),
        source: TestSource::Url("https://v/1.mp4".to_owned()),
    };
    let watch = Watch {
        media_id: "movie:tt1".to_owned(),
        kind: MediaKind::Movie,
        title: "Title".to_owned(),
        poster_url: None,
        tmdb_id: 7,
    };
    let play = Play {
        item,
        watch,
        start: None,
    };
    assert_eq!(movie.act(Action::Ok), Outcome::Pick(play));
    assert_eq!(
        movie.act(Action::Back),
        Outcome::Stay,
        "back to the details"
    );
    assert_eq!(movie.streams(), None);
    movie.act(Action::Ok);
    movie.take_streams("tt1", Vec::new());
    assert_eq!((movie.message(), movie.streams()), (NO_STREAMS, None));
}

#[test]
fn an_episode_asks_its_streams_with_the_series_id() {
    let (mut series, _) = DetailsState::new(&poster(MediaKind::Series, 2));
    let mut details = info(MediaKind::Series, 2, &[1]);
    details.stream_id = Some("tt9".to_owned());
    series.take_details(details);
    series.take_season(2, 1, episodes(3));
    series.act(Action::Right);
    series.act(Action::Down);
    let asked = Query::Streams {
        kind: MediaKind::Series,
        id: "tt9:1:2".to_owned(),
    };
    assert_eq!(series.act(Action::Ok), Outcome::Ask(asked));
    series.take_streams("tt9:1:2", vec![stream(Some("https://v/2.mp4"))]);
    let Outcome::Pick(play) = series.act(Action::Ok) else {
        panic!("the episode does not play");
    };
    assert_eq!(play.watch.media_id, "series:tt9:1:2");
    assert_eq!(
        (play.watch.kind, play.watch.tmdb_id),
        (MediaKind::Series, 2)
    );
}

#[test]
fn a_stream_picked_can_resume_where_it_was_left_or_start_over() {
    let (mut movie, _) = DetailsState::new(&poster(MediaKind::Movie, 7));
    let mut details = info(MediaKind::Movie, 7, &[]);
    details.stream_id = Some("tt1".to_owned());
    movie.take_details(details);
    movie.act(Action::Ok);
    movie.take_streams("tt1", vec![stream(Some("https://v/1.mp4"))]);
    let Outcome::Pick(play) = movie.act(Action::Ok) else {
        panic!("no stream picked");
    };
    movie.offer_resume(play.clone(), 252.0);
    let lines = vec![
        ("Resume from 0:04:12".to_owned(), String::new()),
        (START_OVER.to_owned(), String::new()),
    ];
    assert_eq!(movie.streams(), Some((lines, 0, 0)));
    let resumed = Play {
        start: Some(252.0),
        ..play.clone()
    };
    assert_eq!(movie.act(Action::Ok), Outcome::Play(resumed));
    movie.act(Action::Down);
    assert_eq!(movie.act(Action::Ok), Outcome::Play(play));
    assert_eq!(
        movie.act(Action::Back),
        Outcome::Stay,
        "back to the streams"
    );
    assert_eq!(movie.streams().map(|(lines, _, _)| lines.len()), Some(1));
}

#[test]
fn a_series_asks_each_focused_season_and_moves_in_its_episodes() {
    let (mut series, _) = DetailsState::new(&poster(MediaKind::Series, 2));
    let first = series.take_details(info(MediaKind::Series, 2, &[1, 2, 0]));
    assert_eq!(first, Some(Query::Season { id: 2, number: 1 }));
    series.act(Action::Right);
    assert_eq!(series.seasons_focus(), (0, 0, false), "no episodes yet");
    series.take_season(2, 1, episodes(8));
    series.act(Action::Right);
    assert_eq!(series.seasons_focus(), (0, 0, true));
    for _ in 0..7 {
        series.act(Action::Down);
    }
    let (list, episode, top) = series.episodes();
    assert_eq!((list.len(), episode, top), (8, 7, 2));
    series.act(Action::Ok);
    assert_eq!(series.message(), NO_STREAMS);
    series.act(Action::Left);
    assert_eq!(
        series.act(Action::Down),
        Outcome::Ask(Query::Season { id: 2, number: 2 })
    );
    assert_eq!(series.episodes().0.len(), 0);
    series.take_season(2, 1, episodes(3));
    assert_eq!(
        series.episodes().0.len(),
        0,
        "an old season's answer is ignored"
    );
    series.act(Action::Down);
    assert_eq!(series.act(Action::Down), Outcome::Stay, "the last season");
}

#[test]
fn a_stremio_series_asks_its_meta_and_has_its_episodes_from_it() {
    let mut shown = poster(MediaKind::Series, 0);
    shown.stremio = Some(StremioTitle {
        addon: "https://a/manifest.json".to_owned(),
        id: "tt9".to_owned(),
    });
    let (mut series, query) = DetailsState::new(&shown);
    assert_eq!(query, Query::Meta(shown.clone()));
    assert_eq!(series.take_details(info(MediaKind::Series, 0, &[1])), None);
    assert_eq!(
        series.info(),
        None,
        "a TMDB title with id 0 is not this one"
    );
    let mut details = info(MediaKind::Series, 0, &[1, 2]);
    details.poster = shown;
    details.episodes = (episodes(3).into_iter())
        .map(|episode| (if episode.number == 3 { 2 } else { 1 }, episode))
        .collect();
    assert_eq!(series.take_details(details), None, "no season query");
    assert_eq!(series.episodes().0.len(), 2);
    assert_eq!(series.act(Action::Down), Outcome::Stay);
    let (second, _, _) = series.episodes();
    assert_eq!(second[0].name, "Episode 3");
}

#[test]
fn the_facts_and_episode_lines_read_well() {
    let movie = info(MediaKind::Movie, 1, &[]);
    assert_eq!(
        facts(MediaKind::Movie, &movie),
        "2011 · 55 min · Drama, Action"
    );
    let series = info(MediaKind::Series, 2, &[1, 2, 0]);
    assert_eq!(
        facts(MediaKind::Series, &series),
        "2011 · 2 seasons · Drama, Action"
    );
    let one = TitleDetails {
        year: None,
        genres: Vec::new(),
        ..info(MediaKind::Series, 2, &[1])
    };
    assert_eq!(facts(MediaKind::Series, &one), "1 season");
    let mut episode = episodes(1).remove(0);
    assert_eq!(episode_line(&episode), "1  Episode 1 · 50 min");
    episode.runtime_minutes = None;
    assert_eq!(episode_line(&episode), "1  Episode 1");
}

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
