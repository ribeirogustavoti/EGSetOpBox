// SPDX-License-Identifier: GPL-3.0-only
//! The space around a picture in a corner (Chat Master D-438).

use egsob_player::Margins;

use super::{Picture, margins};

const WINDOW: (u32, u32) = (1920, 1080);

#[test]
fn the_guide_picture_is_at_the_top_right() {
    let picture = Picture {
        x: 1400,
        y: 40,
        width: 480,
        height: 270,
    };
    let Ok(Margins {
        left,
        top,
        right,
        bottom,
    }) = margins(picture, WINDOW)
    else {
        panic!("the picture is inside the window");
    };
    assert!((left - 1400.0 / 1920.0).abs() < 1e-9);
    assert!((top - 40.0 / 1080.0).abs() < 1e-9);
    assert!((right - 40.0 / 1920.0).abs() < 1e-9);
    assert!((bottom - 770.0 / 1080.0).abs() < 1e-9);
}

#[test]
fn a_picture_past_the_window_is_refused() {
    let picture = Picture {
        x: 1500,
        y: 40,
        width: 480,
        height: 270,
    };
    assert!(margins(picture, WINDOW).is_err());
    let empty = Picture {
        x: 0,
        y: 0,
        width: 0,
        height: 0,
    };
    assert!(margins(empty, (0, 0)).is_err());
}
