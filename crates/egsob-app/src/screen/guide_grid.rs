// SPDX-License-Identifier: GPL-3.0-only
//! The guide grid (Chat Master D-311, D-396): the Guide key opens it over any section, and
//! over a title's details, for the channels of the group Live TV shows, 3 hours across from
//! the current half hour. Up/Down move between channels, Left/Right between programmes, OK
//! plays the channel, Back or Guide closes it. While a live channel plays it opens over the
//! video, which goes to a picture at the top right, with 6 rows (D-438).

use chrono::{Local, TimeZone};
use egsob_core::{Action, Channel, Picture, Playback, Programme, Store, log};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use super::State;
use super::list::ListFocus;
use crate::ui::{GuideBlock, Placeholder};

/// The channels that fit on the screen, and below the picture over the video.
const ROWS: usize = 8;
const ROWS_OVER_VIDEO: usize = 6;

/// The picture over the video, in logical pixels: its size and its space from the top and
/// right edges (D-438).
const PICTURE: (u32, u32) = (480, 270);
const PICTURE_EDGE: u32 = 40;

/// The time across the grid: 3 hours.
const SPAN: i64 = 3 * 3_600;

/// The step of the times across: 30 minutes.
const HALF_HOUR: i64 = 1_800;

/// The open grid: its channels (indices in the channel list), their programmes in the
/// 3 hours from `from`, the focused channel and the focused programme in its row.
#[derive(Debug)]
pub(super) struct GuideGrid {
    from: i64,
    rows: Vec<usize>,
    programmes: Vec<Vec<Programme>>,
    focus: ListFocus,
    column: usize,
    /// The rows shown at once.
    page: usize,
}

impl GuideGrid {
    /// A grid from the half hour of `now` (Unix seconds) with `rows` and their `programmes`,
    /// `page` of them at once, focused on row `row` and the programme on at `now`.
    pub(super) fn new(
        rows: Vec<usize>,
        programmes: Vec<Vec<Programme>>,
        (row, page): (usize, usize),
        now: i64,
    ) -> Self {
        let mut focus = ListFocus::new(rows.len(), page);
        focus.set(row);
        let mut grid = Self {
            from: now - now.rem_euclid(HALF_HOUR),
            rows,
            programmes,
            focus,
            column: 0,
            page,
        };
        grid.column = grid.column_at(now);
        grid
    }

    /// The focused channel, as an index in the channel list.
    pub(super) fn channel(&self) -> Option<usize> {
        self.rows.get(self.focus.focus()).copied()
    }

    /// The focused programme, if its row has any.
    pub(super) fn programme(&self) -> Option<&Programme> {
        self.row_programmes().get(self.column)
    }

    /// Moves to the channel `by` rows down (up when negative), on the programme on when the
    /// focused one starts.
    pub(super) fn step_row(&mut self, by: isize) {
        let at = self
            .programme()
            .map_or(self.from, |programme| programme.start.max(self.from));
        self.focus.step(by);
        self.column = self.column_at(at);
    }

    /// Moves to the programme `by` places later (earlier when negative) in the row, stopping
    /// at the first and the last.
    pub(super) fn step_column(&mut self, by: isize) {
        let last = self.row_programmes().len().saturating_sub(1);
        self.column = self.column.saturating_add_signed(by).min(last);
    }

    fn row_programmes(&self) -> &[Programme] {
        (self.programmes.get(self.focus.focus())).map_or(&[], Vec::as_slice)
    }

    /// The programme of the focused row on at `at`, else the first.
    fn column_at(&self, at: i64) -> usize {
        (self.row_programmes().iter())
            .position(|programme| programme.start <= at && at < programme.stop)
            .unwrap_or(0)
    }
}

/// What `action` does with the grid on the list, or over the video (`on_video`): Guide opens
/// it, but not over a text-entry screen (D-396), nor over an item that is not a channel
/// (D-438); while it is open it takes every action. True when the grid took the action.
pub(super) fn act(state: &mut State, action: Action, now: i64, on_video: bool) -> bool {
    let Some(grid) = &mut state.guide_grid else {
        let typing = state.settings.is_typing() || state.home.is_typing();
        let channel = state.autoplay.channel().filter(|_| on_video);
        if action == Action::Guide && !typing && (channel.is_some() || !on_video) {
            open(state, now, channel);
            return true;
        }
        return false;
    };
    match action {
        Action::Up => grid.step_row(-1),
        Action::Down => grid.step_row(1),
        Action::Left => grid.step_column(-1),
        Action::Right => grid.step_column(1),
        Action::Ok => {
            if let Some(index) = grid.channel() {
                state.autoplay.play(index);
            }
            state.guide_grid = None;
        }
        Action::Back | Action::Guide => state.guide_grid = None,
        _ => {}
    }
    true
}

/// Opens the grid on the channels of the group shown, focused on the list's channel, or over
/// the video of `playing`, focused on it when the group has it.
fn open(state: &mut State, now: i64, playing: Option<usize>) {
    let rows = state.groups.visible(&state.channels);
    let from = now - now.rem_euclid(HALF_HOUR);
    let store = state.settings.store();
    let programmes = (rows.iter())
        .map(|index| programmes(store, &state.channels[*index], from))
        .collect();
    let row = (playing.and_then(|index| rows.iter().position(|row| *row == index)))
        .unwrap_or_else(|| state.list.focus())
        .min(rows.len().saturating_sub(1));
    let page = if playing.is_some() {
        ROWS_OVER_VIDEO
    } else {
        ROWS
    };
    state.guide_grid = Some(GuideGrid::new(rows, programmes, (row, page), now));
}

/// The programmes of `channel` in the 3 hours from `from`; none without a store.
fn programmes(store: Option<&Store>, channel: &Channel, from: i64) -> Vec<Programme> {
    store
        .and_then(|store| store.programmes(channel, from, from + SPAN).ok())
        .unwrap_or_default()
}

/// Shows the grid when it is open over a section or the video (`shown`); closes it
/// elsewhere.
pub(super) fn show(window: &Placeholder, state: &mut State, shown: bool) {
    if !shown {
        state.guide_grid = None;
    }
    window.set_guide_visible(state.guide_grid.is_some());
    let Some(grid) = &state.guide_grid else {
        return;
    };
    let top = grid.focus.top();
    window.set_guide_heading(state.groups.name().into());
    let times: Vec<SharedString> = (0..6)
        .map(|step| clock(grid.from + step * HALF_HOUR).into())
        .collect();
    window.set_guide_times(ModelRc::new(VecModel::from(times)));
    let channels: Vec<SharedString> = (grid.rows.iter().skip(top).take(grid.page))
        .map(|index| {
            let channel = &state.channels[*index];
            format!("{}  {}", channel.number, channel.name).into()
        })
        .collect();
    window.set_guide_channels(ModelRc::new(VecModel::from(channels)));
    let (blocks, focused) = blocks(grid);
    window.set_guide_blocks(ModelRc::new(VecModel::from(blocks)));
    window.set_guide_block(focused);
    window.set_guide_row(i32::try_from(grid.focus.focus() - top).unwrap_or_default());
    show_info(window, grid.programme());
}

/// The blocks of the rows on screen, and the index of the focused one (-1 when none).
fn blocks(grid: &GuideGrid) -> (Vec<GuideBlock>, i32) {
    let top = grid.focus.top();
    let mut blocks = Vec::new();
    let mut focused = -1;
    for (row, programmes) in grid.programmes.iter().enumerate().skip(top).take(grid.page) {
        for (column, programme) in programmes.iter().enumerate() {
            if row == grid.focus.focus() && column == grid.column {
                focused = i32::try_from(blocks.len()).unwrap_or(-1);
            }
            blocks.push(block(grid.from, row - top, programme));
        }
    }
    (blocks, focused)
}

/// The block of `programme` on screen row `row`, clipped to the 3 hours from `from`.
#[expect(
    clippy::cast_precision_loss,
    reason = "times within 3 hours fit in f32"
)]
pub(super) fn block(from: i64, row: usize, programme: &Programme) -> GuideBlock {
    let start = programme.start.clamp(from, from + SPAN);
    let stop = programme.stop.clamp(from, from + SPAN);
    GuideBlock {
        row: i32::try_from(row).unwrap_or_default(),
        start: (start - from) as f32 / SPAN as f32,
        width: (stop - start) as f32 / SPAN as f32,
        title: programme.title.as_str().into(),
    }
}

/// Puts the video in the picture while the grid shows over it (`on_video`), and back in the
/// whole window once it closes. Writes the window's size, its scale and the picture (D-454).
pub(super) fn place_video(
    window: &Placeholder,
    state: &mut State,
    playback: Playback,
    on_video: bool,
) {
    let wanted = on_video && state.guide_grid.is_some();
    if wanted == state.in_corner {
        return;
    }
    state.in_corner = wanted;
    let (size, scale) = (window.window().size(), window.window().scale_factor());
    let picture = wanted.then(|| picture(size.width, scale));
    if let Some(p) = &picture {
        log::info(&format!(
            "guide picture: window {}x{} at scale {scale}, picture {}x{} at {},{}",
            size.width, size.height, p.width, p.height, p.x, p.y
        ));
    }
    if let Err(error) = playback.show_in(picture, (size.width, size.height)) {
        log::warn(&format!("guide picture: {error}"));
    }
}

/// The picture at the top right of a window `width` pixels wide, at `scale` pixels to a
/// logical pixel.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a picture of a few hundred pixels at a small scale fits in u32"
)]
pub(super) fn picture(width: u32, scale: f32) -> Picture {
    let pixels = |logical: u32| (f64::from(logical) * f64::from(scale)).round() as u32;
    let (picture_width, edge) = (pixels(PICTURE.0), pixels(PICTURE_EDGE));
    Picture {
        x: width.saturating_sub(picture_width + edge),
        y: edge,
        width: picture_width,
        height: pixels(PICTURE.1),
    }
}

/// The time, title and description of `programme` at the bottom of the grid.
fn show_info(window: &Placeholder, programme: Option<&Programme>) {
    let (time, title, text) = match programme {
        Some(programme) => (
            format!("{}–{}", clock(programme.start), clock(programme.stop)),
            programme.title.clone(),
            programme.description.clone().unwrap_or_default(),
        ),
        None => (
            String::new(),
            "No guide for this channel".to_owned(),
            String::new(),
        ),
    };
    window.set_guide_info_time(time.into());
    window.set_guide_info_title(title.into());
    window.set_guide_info_text(text.into());
}

/// `HH:MM` in the box's time zone.
pub(super) fn clock(at: i64) -> String {
    Local
        .timestamp_opt(at, 0)
        .single()
        .map_or_else(String::new, |time| time.format("%H:%M").to_string())
}

#[cfg(test)]
mod tests;
