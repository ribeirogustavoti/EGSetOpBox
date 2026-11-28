// SPDX-License-Identifier: GPL-3.0-only
//! Runs auto-play every 250 ms and shows its screen (Chat Master D-188).

use std::path::Path;
use std::time::{Duration, Instant};

use egsob_core::{Playback, PlaybackEvent, TEST_MEDIA_PATH, load_test_media};
use slint::{ComponentHandle, Timer, TimerMode};

use crate::autoplay::{AutoPlay, Report, Screen};
use crate::ui::Placeholder;

/// How often the player is polled and the screen updated.
const TICK: Duration = Duration::from_millis(250);

/// Starts auto-play of the test list on `playback` and shows its screens in `window`.
///
/// Keep the returned timer alive as long as the UI runs. If the test list cannot be read,
/// the error screen stays with the reason and nothing plays.
pub fn start(window: &Placeholder, playback: Playback) -> Timer {
    let timer = Timer::default();
    let items = match load_test_media(Path::new(TEST_MEDIA_PATH)) {
        Ok(items) => items,
        Err(error) => {
            eprintln!("egsob: test list {TEST_MEDIA_PATH}: {error}");
            let reason = error.to_string();
            show(
                window,
                &Screen::Error {
                    title: "Test list".to_owned(),
                    reason,
                },
            );
            return timer;
        }
    };
    let Some(mut autoplay) = AutoPlay::new(items, Instant::now()) else {
        return timer;
    };
    let weak = window.as_weak();
    timer.start(TimerMode::Repeated, TICK, move || {
        if let Some(window) = weak.upgrade() {
            step(&mut autoplay, playback, &window);
        }
    });
    timer
}

/// One tick: passes the player's events on, loads the next item when due, shows the screen.
fn step(autoplay: &mut AutoPlay, playback: Playback, window: &Placeholder) {
    let now = Instant::now();
    while let Some(event) = playback.next_event() {
        autoplay.report(report(event), now);
    }
    autoplay.tick(now);
    if let Some(url) = autoplay.take_load()
        && let Err(error) = playback.load(&url)
    {
        autoplay.report(Report::Failed(error.to_string()), now);
    }
    show(window, &autoplay.screen(now));
}

/// Turns core's event into auto-play's report; failures also go to stderr (journald).
fn report(event: PlaybackEvent) -> Report {
    match event {
        PlaybackEvent::Started => Report::Started,
        PlaybackEvent::Ended => Report::Ended,
        PlaybackEvent::Failed(error) => {
            eprintln!("egsob: playback failed: {error}");
            Report::Failed(error.to_string())
        }
    }
}

/// Sets the window's properties for `screen`.
fn show(window: &Placeholder, screen: &Screen) {
    let (video, title, reason) = match screen {
        Screen::Splash => (false, "", ""),
        Screen::Video => (true, "", ""),
        Screen::Error { title, reason } => (false, title.as_str(), reason.as_str()),
    };
    window.set_video_visible(video);
    window.set_error_title(title.into());
    window.set_error_reason(reason.into());
}
