// SPDX-License-Identifier: GPL-3.0-only
//! A protected channel that the viewer has left (Chat Master D-410), without Google's module.

use std::path::Path;
use std::sync::{Arc, PoisonError};

use super::{HELPER, WidevineStream, open};

#[test]
fn a_channel_that_nobody_waits_for_is_not_opened() {
    let stream = WidevineStream {
        manifest: "https://a/m.mpd".to_owned(),
        licence: "https://a/licence".to_owned(),
    };
    // Any file that is there: it is not loaded.
    let module = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    let wanted = Arc::new(());
    let seen = Arc::downgrade(&wanted);
    drop(wanted);
    let error = open(&module, &stream, &seen).unwrap_err();
    // This reason comes before a helper is looked for or started.
    assert_eq!(error.to_string(), "the channel is no longer wanted");
    let helper = HELPER.lock().unwrap_or_else(PoisonError::into_inner);
    assert!(helper.is_none(), "no helper was started");
}
