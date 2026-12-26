// SPDX-License-Identifier: GPL-3.0-only
//! Home's rows as the window shows them (Chat Master D-327, D-342): poster rows with their
//! images, each file decoded once, the favourite channels' tiles, and a title's details.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use egsob_core::{Channel, Left, MediaKind, Poster, Store, TitleDetails};
use slint::{Image, ModelRc, SharedString, VecModel};

use super::details::{DetailsState, episode_line, facts};
use super::list_screen::now_on;
use crate::ui::{BannerView, DetailsView, HomePoster, HomeRow, StreamLine};

/// The title of the row of favourite channels (D-327).
const FAVOURITES: &str = "Favourite channels";

/// The images decoded so far, by file.
#[derive(Default)]
pub(super) struct Images(HashMap<PathBuf, Image>);

impl Images {
    /// The image in `path`, decoded the first time; `None` without a file or when it cannot
    /// be decoded.
    fn load(&mut self, path: Option<&Path>) -> Option<Image> {
        let path = path?;
        if let Some(image) = self.0.get(path) {
            return Some(image.clone());
        }
        let image = Image::load_from_path(path).ok()?;
        self.0.insert(path.to_owned(), image.clone());
        Some(image)
    }
}

/// The row `title` of `posters`, each with how much of it was watched when `left` says
/// (Continue watching, M11); `None` when there is no poster.
pub(super) fn poster_row(
    title: &str,
    posters: &[Poster],
    left: &[Option<Left>],
    images: &mut Images,
) -> Option<HomeRow> {
    let posters: Vec<HomePoster> = (posters.iter().enumerate())
        .map(|(at, poster)| {
            let image = images.load(poster.image.as_deref());
            let left = left.get(at).copied().flatten();
            HomePoster {
                title: poster.title.as_str().into(),
                subtitle: SharedString::new(),
                has_image: image.is_some(),
                image: image.unwrap_or_default(),
                progress: left.map_or(0.0, |left| share(left.share)),
            }
        })
        .collect();
    let caption = if title.is_empty() {
        String::new()
    } else {
        count(posters.len(), "title")
    };
    (!posters.is_empty()).then(|| row(title, &caption, posters))
}

/// The row of the favourite `channels` (by index in `all`), each with its number, name and
/// the programme on at `now`; `None` when there is none.
pub(super) fn favourites_row(
    all: &[Channel],
    channels: &[usize],
    store: Option<&Store>,
    now: i64,
) -> Option<HomeRow> {
    let tiles: Vec<HomePoster> = (channels.iter())
        .map(|index| {
            let channel = &all[*index];
            HomePoster {
                title: format!("{}  {}", channel.number, channel.name).into(),
                subtitle: now_on(store, channel, now).into(),
                image: Image::default(),
                has_image: false,
                progress: 0.0,
            }
        })
        .collect();
    let caption = count(tiles.len(), "channel");
    (!tiles.is_empty()).then(|| row(FAVOURITES, &caption, tiles))
}

/// `share` (0 to 1) for the window.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a share from 0 to 1 fits in f32"
)]
fn share(share: f64) -> f32 {
    share as f32
}

/// `n` and `noun` in capitals, plural but for one, e.g. `20 TITLES`.
fn count(n: usize, noun: &str) -> String {
    let plural = if n == 1 { "" } else { "s" };
    format!("{n} {noun}{plural}").to_uppercase()
}

/// A row titled `title` with `caption` and `posters`.
fn row(title: &str, caption: &str, posters: Vec<HomePoster>) -> HomeRow {
    HomeRow {
        title: title.into(),
        caption: caption.into(),
        posters: ModelRc::new(VecModel::from(posters)),
        first: 0,
    }
}

/// The details as the window shows them (D-342).
pub(super) fn details_view(details: &DetailsState, images: &mut Images) -> DetailsView {
    let info = details.info();
    let poster = info.and_then(|info| images.load(info.poster.image.as_deref()));
    let backdrop = info.and_then(|info| images.load(info.backdrop.as_deref()));
    let seasons: Vec<SharedString> = (info.iter())
        .flat_map(|info| info.seasons.iter())
        .map(|season| season.name.as_str().into())
        .collect();
    let (season, seasons_top, in_episodes) = details.seasons_focus();
    let (episodes, episode, episodes_top) = details.episodes();
    let episodes: Vec<SharedString> = episodes.iter().map(|e| episode_line(e).into()).collect();
    let streams = details.streams();
    let (lines, stream, streams_top) = streams.clone().unwrap_or_default();
    let stream_lines: Vec<StreamLine> = (lines.into_iter())
        .map(|(name, title)| StreamLine {
            name: name.into(),
            title: title.into(),
        })
        .collect();
    DetailsView {
        visible: true,
        title: details.title().into(),
        facts: info
            .map_or_default(|info| facts(details.kind(), info))
            .into(),
        overview: info.map_or_default(|info| info.overview.as_str()).into(),
        has_poster: poster.is_some(),
        poster: poster.unwrap_or_default(),
        has_backdrop: backdrop.is_some(),
        backdrop: backdrop.unwrap_or_default(),
        series: details.kind() == MediaKind::Series,
        seasons: ModelRc::new(VecModel::from(seasons)),
        season: index(season),
        seasons_top: index(seasons_top),
        in_episodes,
        episodes: ModelRc::new(VecModel::from(episodes)),
        episode: index(episode),
        episodes_top: index(episodes_top),
        in_streams: streams.is_some(),
        streams: ModelRc::new(VecModel::from(stream_lines)),
        stream: index(stream),
        streams_top: index(streams_top),
        stream_filter: details.stream_filter().into(),
        message: details.message().into(),
    }
}

/// The banner as the window shows them (M11): the title of `kind`, its details once they
/// came, and the focused button (0 none, 1 `Play`, 2 `More info`).
pub(super) fn banner_view(
    kind: MediaKind,
    title: &str,
    info: Option<&TitleDetails>,
    focus: i32,
    images: &mut Images,
) -> BannerView {
    let backdrop = info.and_then(|info| images.load(info.backdrop.as_deref()));
    BannerView {
        visible: true,
        kind: match kind {
            MediaKind::Movie => "MOVIE",
            MediaKind::Series => "SERIES",
        }
        .into(),
        title: title.into(),
        facts: info.map_or_default(|info| facts(kind, info)).into(),
        overview: info.map_or_default(|info| info.overview.as_str()).into(),
        has_backdrop: backdrop.is_some(),
        backdrop: backdrop.unwrap_or_default(),
        focus,
    }
}

/// `value` for the window.
pub(super) fn index(value: usize) -> i32 {
    i32::try_from(value).unwrap_or_default()
}
