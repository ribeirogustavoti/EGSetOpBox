// SPDX-License-Identifier: GPL-3.0-only
use super::clean;

#[test]
fn emoji_are_left_out_and_lines_kept() {
    let title = "Movie.2160p.mkv\n👤 52 💾 14.2 GB ⚙️ ThePirateBay\n🇬🇧 / 🇫🇷";
    assert_eq!(clean(title), "Movie.2160p.mkv\n52 14.2 GB ThePirateBay\n/");
}

#[test]
fn spaces_are_squeezed_and_empty_lines_dropped() {
    assert_eq!(clean("  Torrentio \n\n 4k   HDR  "), "Torrentio\n4k HDR");
    assert_eq!(clean("🎬\n"), "");
}

#[test]
fn other_text_stays_as_given() {
    assert_eq!(clean("Café – 1080p · ½ «VF»"), "Café – 1080p · ½ «VF»");
}
