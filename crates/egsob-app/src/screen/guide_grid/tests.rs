// SPDX-License-Identifier: GPL-3.0-only
//! Moving on the guide grid and the programmes' blocks.

use egsob_core::{Picture, Programme};

use super::{GuideGrid, block, picture};

fn programme(start: i64, stop: i64, title: &str) -> Programme {
    Programme {
        start,
        stop,
        title: title.to_owned(),
        description: None,
    }
}

/// Two channels from 10 800 s (03:00 UTC): the first with three programmes, the second with
/// one long programme; a third channel without programmes.
fn grid(row: usize, now: i64) -> GuideGrid {
    let first = vec![
        programme(9_000, 12_600, "Night"),
        programme(12_600, 14_400, "Morning"),
        programme(14_400, 30_000, "Day"),
    ];
    let second = vec![programme(0, 40_000, "All day")];
    GuideGrid::new(
        vec![4, 7, 9],
        vec![first, second, Vec::new()],
        (row, 8),
        now,
    )
}

fn title(grid: &GuideGrid) -> Option<&str> {
    grid.programme().map(|programme| programme.title.as_str())
}

#[test]
fn opens_on_the_programme_on_now() {
    let grid = grid(0, 13_000);
    assert_eq!(grid.channel(), Some(4));
    assert_eq!(title(&grid), Some("Morning"));
    assert_eq!(grid.from, 12_600);
}

#[test]
fn left_and_right_move_within_the_row_and_stop_at_its_ends() {
    let mut grid = grid(0, 13_000);
    grid.step_column(1);
    assert_eq!(title(&grid), Some("Day"));
    grid.step_column(1);
    assert_eq!(title(&grid), Some("Day"));
    grid.step_column(-5);
    assert_eq!(title(&grid), Some("Night"));
}

#[test]
fn up_and_down_move_between_channels_keeping_the_time() {
    let mut grid = grid(0, 13_000);
    grid.step_column(1);
    grid.step_row(1);
    assert_eq!(grid.channel(), Some(7));
    assert_eq!(title(&grid), Some("All day"));
    grid.step_row(1);
    assert_eq!(grid.channel(), Some(9));
    assert_eq!(title(&grid), None);
    grid.step_row(-2);
    assert_eq!(grid.channel(), Some(4));
    assert_eq!(title(&grid), Some("Morning"));
}

#[test]
fn blocks_are_clipped_to_the_three_hours() {
    let night = block(12_600, 1, &programme(9_000, 14_400, "Night"));
    assert_eq!(night.row, 1);
    assert!(night.start.abs() < f32::EPSILON);
    assert!((night.width - 1.0 / 6.0).abs() < 1e-6);
    let late = block(12_600, 0, &programme(20_700, 40_000, "Late"));
    assert!((late.start - 0.75).abs() < 1e-6);
    assert!((late.width - 0.25).abs() < 1e-6);
}

#[test]
fn the_picture_is_at_the_top_right() {
    let at = |x, y, width, height| Picture {
        x,
        y,
        width,
        height,
    };
    assert_eq!(picture(1920, 1.0), at(1400, 40, 480, 270));
    assert_eq!(picture(3840, 2.0), at(2800, 80, 960, 540));
}
