// SPDX-License-Identifier: GPL-3.0-only
//! The search's path and answer.

use super::{Query, search_answer, search_path};

#[test]
fn a_movie_is_searched_by_its_imdb_number_with_sorted_languages() {
    let query = Query {
        imdb: 1_254_207,
        episode: None,
    };
    assert_eq!(
        search_path(&query, &["pt-BR", "en", "fr", "nl"]),
        "subtitles?imdb_id=1254207&languages=en,fr,nl,pt-br"
    );
}

#[test]
fn an_episode_is_searched_by_its_series_season_and_number() {
    let query = Query {
        imdb: 944_947,
        episode: Some((1, 2)),
    };
    assert_eq!(
        search_path(&query, &["en"]),
        "subtitles?episode_number=2&languages=en&parent_imdb_id=944947&season_number=1"
    );
}

#[test]
fn each_file_of_the_answer_is_found_most_downloaded_first() {
    let text = r#"{"total_count":2,"data":[
        {"attributes":{"language":"en","release":"Film.720p","download_count":10,
            "hearing_impaired":true,"files":[{"file_id":1}]}},
        {"attributes":{"language":"pt-BR","release":"Film.1080p","download_count":90,
            "files":[{"file_id":2},{"file_id":3}]}}]}"#;
    let found = search_answer(text).unwrap_or_else(|e| panic!("{e}"));
    let ids: Vec<u64> = found.iter().map(|found| found.file_id).collect();
    assert_eq!(ids, [2, 3, 1]);
    assert_eq!(found[0].language, "pt-BR");
    assert!(found[2].hearing_impaired && !found[0].hearing_impaired);
}

#[test]
fn an_answer_that_is_not_a_search_is_refused() {
    assert!(search_answer("[1, 2]").is_err());
    assert_eq!(search_answer("{}").map(|found| found.len()).ok(), Some(0));
}
