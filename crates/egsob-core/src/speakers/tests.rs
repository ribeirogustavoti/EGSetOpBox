// SPDX-License-Identifier: GPL-3.0-only
//! The speakers' thread, on a box that may have no Bluetooth.

use std::thread;
use std::time::{Duration, Instant};

use super::{Speakers, SpeakersEvent};

#[test]
fn the_thread_says_first_whether_there_is_bluetooth() {
    let speakers = Speakers::start();
    let until = Instant::now() + Duration::from_secs(20);
    let first = loop {
        if let Some(event) = speakers.poll() {
            break event;
        }
        assert!(Instant::now() < until, "no event");
        thread::sleep(Duration::from_millis(50));
    };
    assert!(
        matches!(
            first,
            SpeakersEvent::Unavailable(_) | SpeakersEvent::List(_)
        ),
        "{first:?}"
    );
    // Commands after the thread stopped are dropped without a fault.
    speakers.connect("AA:BB:CC:DD:EE:FF");
}
