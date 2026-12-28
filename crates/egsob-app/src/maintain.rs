// SPDX-License-Identifier: GPL-3.0-only
//! `egsob --maintain`, run by `egsob-maintain.service` (Chat Master D-511), and the nightly
//! database upkeep of the running egsob (D-510).

use std::cell::Cell;
use std::process::ExitCode;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use chrono::{Local, NaiveDate, Timelike};
use egsob_core::{Playback, Store, log, maintain_database, maintain_files};

/// The local hour of the database upkeep.
const HOUR: u32 = 4;

/// How often the hour is looked at.
const EVERY: Duration = Duration::from_mins(10);

/// Removes the files of D-511 and writes one journal line.
pub fn run() -> ExitCode {
    log::info(&maintain_files());
    ExitCode::SUCCESS
}

/// Starts the nightly database upkeep: once a day, in the 04:00 hour, when nothing plays
/// (no item, or paused), on its own thread with its own connection. Keep the timer.
pub fn nightly(playback: Option<Playback>) -> slint::Timer {
    let done = Cell::new(None::<NaiveDate>);
    let timer = slint::Timer::default();
    timer.start(slint::TimerMode::Repeated, EVERY, move || {
        let now = Local::now();
        let today = now.date_naive();
        if now.hour() != HOUR || done.get() == Some(today) || !idle(playback) {
            return;
        }
        done.set(Some(today));
        thread::spawn(upkeep);
    });
    timer
}

/// Whether nothing plays.
fn idle(playback: Option<Playback>) -> bool {
    playback.is_none_or(|playback| {
        playback.position().is_none() || playback.is_paused().unwrap_or(false)
    })
}

/// Prunes and, once a week, compacts the database, and writes the journal line.
fn upkeep() {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| {
            i64::try_from(elapsed.as_secs()).unwrap_or(i64::MAX)
        });
    match Store::open().and_then(|store| maintain_database(&store, now)) {
        Ok(line) => log::info(&line),
        Err(error) => log::warn(&format!("maintenance: database: {error}")),
    }
}
