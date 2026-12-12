// SPDX-License-Identifier: GPL-3.0-only
//! The remote without an adapter (Chat Master D-246).

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use egsob_core::Remote;

#[test]
fn a_missing_adapter_gives_no_events() {
    let notified = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&notified);
    let remote = Remote::start_on(Path::new("/nonexistent/cec0"), move || {
        flag.store(true, Ordering::SeqCst);
    });
    thread::sleep(Duration::from_millis(200));
    assert_eq!(remote.try_next(), None);
    assert!(!notified.load(Ordering::SeqCst));
}
