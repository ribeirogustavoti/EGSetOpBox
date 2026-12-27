// SPDX-License-Identifier: GPL-3.0-only
//! What changes Home's rows (Chat Master D-327, D-342): the feed's rows (TMDB's and the
//! Stremio catalogs', D-333), the catalog's answers (the grid's pages, the details and their
//! episodes) and the favourite channels.

use egsob_core::{Answer, CONTINUE_WATCHING, HomeRows, log};
use slint::Model;

use super::super::State;
use super::super::home::Page;
use super::super::home_rows::{favourites_row, poster_row};
use super::super::list_screen::unix_now;
use super::{Banner, FAILED, HomeScreen, NO_KEY, ToRows};

/// Shown when a search found nothing (D-342).
const NOTHING_FOUND: &str = "Nothing found";
use crate::ui::HomeRow;

/// Takes the rows the feed sent, loading their posters; Continue watching's show how much
/// of each was watched, and the banner's title is chosen, its details asked (M11).
pub(super) fn take_feed(state: &mut State) {
    let Some(rows) = state.home.feed.take() else {
        return;
    };
    let home = &mut state.home;
    let (no_key, rows) = match rows {
        HomeRows::NoKey(rows) => (true, rows),
        HomeRows::Rows(rows) => (false, rows),
    };
    home.no_key = no_key;
    home.feed_posters = (rows.iter())
        .filter(|row| !row.posters.is_empty())
        .map(|row| row.posters.clone())
        .collect();
    let left = match (rows.first(), state.settings.store()) {
        (Some(row), Some(store)) if row.title == CONTINUE_WATCHING => store.left_at(&row.posters),
        _ => Vec::new(),
    };
    home.feed_rows = (rows.iter().enumerate())
        .filter_map(|(at, row)| {
            let left = if at == 0 { &left[..] } else { &[] };
            poster_row(&row.title, &row.posters, left, &mut home.images)
        })
        .collect();
    let banner = Banner::choose(&rows, &left);
    match banner {
        Some((banner, _)) if home.banner.as_ref().is_some_and(|old| old.shows(&banner)) => {}
        Some((banner, query)) => {
            home.queries.ask(query);
            home.banner = Some(banner);
        }
        None => home.banner = None,
    }
    home.favourites.1 = -1;
}

/// Takes the catalog's answers: the details shown, their episodes, the grid's pages, the
/// search's results (writing `search "<text>": <n> results`, D-331), or why they did not
/// come.
pub(super) fn take_answers(home: &mut HomeScreen) {
    while let Some(answer) = home.queries.take() {
        if let (Some(banner), Answer::Details(info)) = (&mut home.banner, &answer) {
            banner.take_details(info);
        }
        if let Some(details) = &mut home.details {
            match &answer {
                Answer::Details(info) => {
                    if let Some(query) = details.take_details((**info).clone()) {
                        home.queries.ask(query);
                    }
                }
                Answer::Season {
                    id,
                    number,
                    episodes,
                } => {
                    if let Some(query) = details.take_season(*id, *number, episodes.clone()) {
                        home.queries.ask(query);
                    }
                }
                Answer::Streams { id, streams } => details.take_streams(id, streams.clone()),
                Answer::NoKey => details.set_message(NO_KEY),
                Answer::Failed(_) => details.set_message(FAILED),
                _ => {}
            }
        }
        let Some((page, message)) = &mut home.page else {
            continue;
        };
        match (answer, page) {
            (
                Answer::Page {
                    kind,
                    page,
                    total_pages,
                    posters,
                },
                Page::Grid(grid),
            ) if kind == grid.kind() => {
                if grid.take(page, total_pages, posters) && home.to_rows == ToRows::FirstPage {
                    home.to_rows = ToRows::Next;
                }
                home.favourites.1 = -1;
            }
            (
                Answer::Search {
                    text,
                    posters,
                    catalogs,
                },
                Page::Search(search),
            ) => {
                if let Some(count) = search.take(&text, posters, catalogs) {
                    log::info(&format!("search \"{text}\": {count} results"));
                    *message = if count == 0 { NOTHING_FOUND } else { "" };
                    home.to_rows = ToRows::Next;
                }
                home.favourites.1 = -1;
            }
            (Answer::NoKey, _) => *message = NO_KEY,
            (Answer::Failed(_), _) => *message = FAILED,
            _ => {}
        }
    }
}

/// Makes the rows again when they changed: the grid's lines or the search's results, or the
/// feed's rows then the
/// favourite channels with the programme now on (also each minute).
pub(super) fn rows(state: &mut State) {
    let channels: Vec<usize> = (state.channels.iter().enumerate())
        .filter(|(_, channel)| channel.favourite)
        .map(|(index, _)| index)
        .collect();
    let now = unix_now();
    let key = (channels, now / 60);
    let home = &state.home;
    if home.favourites == key {
        return;
    }
    let tiles = favourites_row(&state.channels, &key.0, state.settings.store(), now);
    let home = &mut state.home;
    let rows: Vec<HomeRow> = match &home.page {
        Some((page, _)) => (page.rows().iter())
            .filter_map(|(title, posters)| poster_row(title, posters, &[], &mut home.images))
            .collect(),
        None => home.feed_rows.iter().cloned().chain(tiles).collect(),
    };
    home.focus
        .set_rows(rows.iter().map(|row| row.posters.row_count()).collect());
    if home.to_rows == ToRows::Next {
        home.to_rows = ToRows::No;
        home.focus.focus_rows();
    }
    home.model.set_vec(rows);
    home.favourites = key;
}
