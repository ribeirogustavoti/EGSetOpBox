// SPDX-License-Identifier: GPL-3.0-only
//! Loading the module when it is missing or is something else. Google's module itself is
//! never part of the tests (Chat Master D-350).

use std::path::Path;

use egsob_widevine::module::Module;

#[test]
fn a_missing_module_is_an_error() {
    let error = Module::open(Path::new("/nonexistent/libwidevinecdm.so")).unwrap_err();
    assert_eq!(
        error.to_string(),
        "Google's Widevine module failed (it cannot be loaded)"
    );
}

#[test]
fn another_library_is_an_error() {
    let error = Module::open(Path::new("libm.so.6")).unwrap_err();
    assert_eq!(
        error.to_string(),
        "Google's Widevine module failed (it does not fit this egsob (step 3))"
    );
}
