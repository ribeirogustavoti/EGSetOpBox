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
