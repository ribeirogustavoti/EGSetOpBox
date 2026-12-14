// SPDX-License-Identifier: GPL-3.0-only
//! A title's details, a season's episodes and search on TMDB, from a local HTTP server
//! (Chat Master D-328, D-330, D-331).

mod server;

use egsob_catalog::{Kind, Season, Tmdb};

const MOVIE: &str = r#"{"id":27205,"title":"Inception","release_date":"2010-07-15",
 "poster_path":"/p.jpg","overview":"Dreams.","runtime":148,"imdb_id":"tt1375666",
 "genres":[{"id":28,"name":"Action"},{"id":878,"name":"Science Fiction"}],
 "external_ids":{"imdb_id":"tt1375666"}}"#;

const SERIES: &str = r#"{"id":1399,"name":"Game of Thrones","first_air_date":"2011-04-17",
 "episode_run_time":[60],"genres":[{"id":18,"name":"Drama"}],"external_ids":{"imdb_id":"tt0944947"},
 "seasons":[{"season_number":0,"name":"Specials","episode_count":5},
  {"season_number":2,"name":"Season 2","episode_count":10},
  {"season_number":1,"name":"Season 1","episode_count":10}]}"#;

const SEASON: &str = r#"{"episodes":[
 {"episode_number":1,"name":"Winter Is Coming","overview":"Ned.","runtime":62},
 {"episode_number":2,"name":"The Kingsroad","runtime":null}]}"#;

const SEARCH: &str = r#"{"page":1,"total_pages":1,"results":[
 {"id":27205,"media_type":"movie","title":"Inception","release_date":"2010-07-15"},
 {"id":5,"media_type":"person","name":"Someone"},
 {"id":1399,"media_type":"tv","name":"Game of Thrones","first_air_date":"2011-04-17"}]}"#;

#[test]
fn a_movie_has_its_runtime_genres_and_imdb_id() {
    let (base, requests) = server::serve(vec![MOVIE.to_owned()]).unwrap();
    let details = Tmdb::with_base(&base, "k")
        .details(Kind::Movie, 27205)
        .unwrap();
    assert_eq!(details.title.name, "Inception");
    assert_eq!(details.runtime_minutes, Some(148));
    assert_eq!(details.genres, ["Action", "Science Fiction"]);
    assert_eq!(details.imdb_id.as_deref(), Some("tt1375666"));
    assert_eq!(details.seasons.len(), 0);
    let request = requests.recv().unwrap();
    assert!(request.starts_with("GET /movie/27205?"), "{request}");
    assert!(
        request.contains("append_to_response=external_ids"),
        "{request}"
    );
}

#[test]
fn a_series_has_its_seasons_in_order_with_the_specials_last() {
    let (base, _requests) = server::serve(vec![SERIES.to_owned()]).unwrap();
    let details = Tmdb::with_base(&base, "k")
        .details(Kind::Series, 1399)
        .unwrap();
    assert_eq!(details.runtime_minutes, Some(60));
    assert_eq!(details.imdb_id.as_deref(), Some("tt0944947"));
    let numbers: Vec<u32> = details.seasons.iter().map(|season| season.number).collect();
    assert_eq!(numbers, [1, 2, 0]);
    assert_eq!(
        details.seasons[0],
        Season {
            number: 1,
            name: "Season 1".to_owned(),
            episodes: 10
        }
    );
}

#[test]
fn a_season_lists_its_episodes() {
    let (base, requests) = server::serve(vec![SEASON.to_owned()]).unwrap();
    let episodes = Tmdb::with_base(&base, "k").season(1399, 1).unwrap();
    assert_eq!(episodes.len(), 2);
    assert_eq!(
        (episodes[0].number, episodes[0].name.as_str()),
        (1, "Winter Is Coming")
    );
    assert_eq!(
        (episodes[0].runtime_minutes, episodes[1].runtime_minutes),
        (Some(62), None)
    );
    assert_eq!(episodes[1].overview, "");
    assert!(
        requests
            .recv()
            .unwrap()
            .starts_with("GET /tv/1399/season/1?")
    );
}

#[test]
fn search_keeps_movies_and_series() {
    let (base, requests) = server::serve(vec![SEARCH.to_owned()]).unwrap();
    let titles = Tmdb::with_base(&base, "k").search("in ception").unwrap();
    let found: Vec<(Kind, &str)> = titles
        .iter()
        .map(|title| (title.kind, title.name.as_str()))
        .collect();
    assert_eq!(
        found,
        [
            (Kind::Movie, "Inception"),
            (Kind::Series, "Game of Thrones")
        ]
    );
    let request = requests.recv().unwrap();
    assert!(request.starts_with("GET /search/multi?"), "{request}");
    assert!(
        request.contains("query=in+ception") || request.contains("query=in%20ception"),
        "{request}"
    );
}
