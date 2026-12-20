// SPDX-License-Identifier: GPL-3.0-only
//! The helper without Google's module, which is never part of the tests (Chat Master D-350).

use std::path::Path;

use egsob_widevine::helper::run;

#[test]
fn without_the_module_the_helper_ends_with_the_reason() {
    let mut output = Vec::new();
    let error = run(
        Path::new("/nonexistent/libwidevinecdm.so"),
        &b"play\thttps://a/m.mpd\thttps://a/licence\n"[..],
        &mut output,
    )
    .unwrap_err();
    assert_eq!(
        error.to_string(),
        "Google's Widevine module failed (it cannot be loaded)"
    );
    assert_eq!(output, b"");
}
