// SPDX-License-Identifier: GPL-3.0-only
//! The playing line.

use super::playing_line;

#[test]
fn the_playing_line_names_the_item() {
    assert_eq!(
        playing_line("Big Buck Bunny (H.264 1080p file)", "in 1.23 s"),
        "playing: Big Buck Bunny (H.264 1080p file) in 1.23 s"
    );
    assert_eq!(playing_line("La Une", ""), "playing: La Une");
}
