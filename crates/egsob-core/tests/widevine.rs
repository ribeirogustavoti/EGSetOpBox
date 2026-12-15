// SPDX-License-Identifier: GPL-3.0-only
//! Widevine streams without Google's module, which is never part of the tests (Chat Master
//! D-350).

use std::path::Path;
use std::thread;
use std::time::Duration;

use egsob_core::{LiveResolve, WidevineStream};

#[test]
fn without_the_module_the_reason_is_given() {
    let stream = WidevineStream {
        manifest: "https://a/m.mpd".to_owned(),
        licence: "https://a/licence".to_owned(),
    };
    let module = Path::new("/nonexistent/libwidevinecdm.so");
    let resolve = LiveResolve::start_widevine_with(module, &stream);
    let result = (0..500).find_map(|_| {
        thread::sleep(Duration::from_millis(10));
        resolve.poll()
    });
    let error = result.unwrap().unwrap_err();
    assert_eq!(error.to_string(), "Widevine is not installed");
}
