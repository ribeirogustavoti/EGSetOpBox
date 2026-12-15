// SPDX-License-Identifier: GPL-3.0-only
//! Display and source of the render error.

use std::error::Error as _;

use egsob_player::PlayerError;

#[test]
fn render_error_names_mpv_render_and_keeps_its_source() {
    let error = PlayerError::Render(libmpv2::Error::Null);
    assert!(error.to_string().starts_with("mpv render: "), "{error}");
    assert!(error.source().is_some());
}

#[test]
fn a_playback_error_says_why_in_words_and_keeps_the_code() {
    for (code, text) in [
        (-13, "the video could not be opened (mpv error -13)"),
        (-17, "the video format is not recognised (mpv error -17)"),
        (-1, "the video could not be played (mpv error -1)"),
    ] {
        let error = PlayerError::Playback(libmpv2::Error::Raw(code));
        assert_eq!(error.to_string(), text);
        assert!(error.source().is_some());
    }
}
