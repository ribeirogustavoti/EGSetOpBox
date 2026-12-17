// SPDX-License-Identifier: GPL-3.0-only
//! Home's focus: the menu, the rows and their scroll.

use egsob_core::{HomeRow, MediaKind, Poster, Query};

use super::{Entry, Grid, HomeFocus, Page, Picked, Search};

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

#[test]
fn back_focuses_a_menu_entry() {
    let mut home = home(&[3]);
    home.focus_menu(Entry::Series);
    assert_eq!(home.menu(), (3, true));
    assert_eq!(home.ok(), Picked::Entry(Entry::Series));
}

fn posters(count: u64) -> Vec<Poster> {
    (0..count)
        .map(|id| Poster {
            kind: MediaKind::Movie,
            tmdb_id: id,
            stremio: None,
            title: format!("Movie {id}"),
            poster_url: None,
            image: None,
        })
        .collect()
}

#[test]
fn a_grid_asks_the_next_page_on_its_last_line() {
    let (mut grid, first) = Grid::new(MediaKind::Movie);
    assert_eq!(
        first,
        Query::Popular {
            kind: MediaKind::Movie,
            page: 1
        }
    );
    assert_eq!(grid.next(0), None);
    assert!(grid.take(1, 2, posters(20)));
    let lengths: Vec<usize> = grid.lines().iter().map(Vec::len).collect();
    assert_eq!(lengths, [6, 6, 6, 2]);
    assert_eq!(grid.next(2), None);
    assert_eq!(
        grid.next(3),
        Some(Query::Popular {
            kind: MediaKind::Movie,
            page: 2
        })
    );
    assert_eq!(grid.next(3), None, "page 2 is still coming");
    assert!(!grid.take(2, 2, posters(20)));
    assert_eq!(grid.lines().len(), 7);
    assert_eq!(grid.next(6), None, "no page 3");
    assert_eq!(grid.kind(), MediaKind::Movie);
}

#[test]
fn a_search_shows_movies_then_series_then_catalogs_as_one_grid() {
    let (mut search, query) = Search::new("in".to_owned());
    assert_eq!(query, Query::Search("in".to_owned()));
    let mut found = posters(2);
    found[0].kind = MediaKind::Series;
    let catalogs = vec![
        HomeRow {
            title: "Top · Example".to_owned(),
            posters: posters(5),
        },
        HomeRow {
            title: "Empty · Example".to_owned(),
            posters: Vec::new(),
        },
    ];
    assert_eq!(search.summary(), "");
    assert_eq!(search.take("other", found.clone(), Vec::new()), None);
    assert_eq!(search.take("in", found.clone(), catalogs.clone()), Some(7));
    assert_eq!(search.summary(), "7 results for “in”");
    assert_eq!(
        search.take("in", found, catalogs),
        None,
        "the second answer has the images"
    );
    let rows = Page::Search(search).rows();
    let sizes: Vec<(&str, usize)> = (rows.iter())
        .map(|(title, posters)| (title.as_str(), posters.len()))
        .collect();
    assert_eq!(sizes, [("", 6), ("", 1)]);
    assert_eq!(rows[0].1[0].kind, MediaKind::Movie, "movies first");
    assert_eq!(rows[0].1[1].kind, MediaKind::Series);
    let (mut grid, _) = Grid::new(MediaKind::Movie);
    grid.take(1, 1, posters(7));
    let lines: Vec<(String, usize)> = (Page::Grid(grid).rows().into_iter())
        .map(|(title, posters)| (title, posters.len()))
        .collect();
    let lines: Vec<(&str, usize)> = lines.iter().map(|(t, n)| (t.as_str(), *n)).collect();
    assert_eq!(lines, [("", 6), ("", 1)]);
}

#[test]
fn the_banner_takes_the_focus_once_then_down_and_up_move_between_it_and_the_rows() {
    let mut home = home(&[3, 2]);
    assert_eq!(home.banner(), (false, 0));
    home.set_banner(true);
    assert_eq!(home.banner(), (true, 1));
    assert_eq!(home.ok(), Picked::Play);
    home.side(1);
    assert_eq!(home.ok(), Picked::MoreInfo);
    home.side(1);
    assert_eq!(home.banner(), (true, 2));
    home.down(1);
    assert_eq!(home.banner(), (false, 0));
    assert_eq!(home.ok(), Picked::Poster { row: 0, column: 0 });
    home.down(1);
    home.down(-1);
    home.down(-1);
    assert_eq!(home.banner(), (true, 2));
}

#[test]
fn left_from_play_reaches_the_menu_and_right_comes_back() {
    let mut home = home(&[3]);
    home.set_banner(true);
    home.side(-1);
    assert_eq!(home.ok(), Picked::Entry(Entry::Home));
    assert_eq!(home.banner(), (true, 0));
    home.down(1);
    assert_eq!(home.ok(), Picked::Entry(Entry::LiveTv));
    home.side(1);
    assert_eq!(home.ok(), Picked::Play);
}

#[test]
fn a_banner_coming_leaves_the_focus_in_the_menu() {
    let mut home = home(&[3]);
    home.set_banner(true);
    home.set_banner(false);
    assert_eq!(home.banner(), (false, 0));
    home.focus_menu(Entry::Home);
    home.set_banner(true);
    assert_eq!(home.ok(), Picked::Entry(Entry::Home));
    home.focus_rows();
    assert_eq!(home.ok(), Picked::Play);
}
