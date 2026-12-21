// SPDX-License-Identifier: GPL-3.0-only
//! Whether the box's clock is synchronised (Chat Master D-435). A Pi has no clock battery: it
//! starts with an old date until the time daemon puts it right, and Google's module must not
//! start before that (D-415). systemd's `timedatectl` gives the kernel's flag, whichever time
//! daemon runs.

use std::process::Command;
use std::sync::Once;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use crate::log;

/// How often the clock is looked at, and how often a waiting stream looks again.
const EVERY: Duration = Duration::from_secs(1);

static SYNCHRONISED: AtomicBool = AtomicBool::new(false);
static WATCH: Once = Once::new();

/// Whether the box's clock is synchronised, or cannot be told: then egsob does not wait for it.
#[must_use]
pub fn clock_synchronised() -> bool {
    SYNCHRONISED.load(Ordering::Acquire)
}

/// Starts looking at the clock, once per process, on its own thread, until it is
/// synchronised.
pub(crate) fn watch() {
    WATCH.call_once(|| {
        thread::spawn(|| {
            let start = Instant::now();
            match synchronised_after(timedatectl, EVERY) {
                Ok(()) => log::info(&format!(
                    "clock synchronised after {:.2} s",
                    start.elapsed().as_secs_f64()
                )),
                Err(reason) => log::warn(&format!("clock: {reason}; not waiting for it")),
            }
            SYNCHRONISED.store(true, Ordering::Release);
        });
    });
}

/// Waits until the clock is synchronised, while `wanted` says so; whether it is.
pub(crate) fn wait(wanted: impl Fn() -> bool) -> bool {
    watch();
    while !clock_synchronised() {
        if !wanted() {
            return false;
        }
        thread::sleep(EVERY / 10);
    }
    true
}

/// Asks `ask` every `every` until it says `yes`; the reason when it cannot be asked.
fn synchronised_after(
    mut ask: impl FnMut() -> Result<String, String>,
    every: Duration,
) -> Result<(), String> {
    while ask()?.trim() != "yes" {
        thread::sleep(every);
    }
    Ok(())
}

/// What `timedatectl` says of the kernel's flag: `yes` or `no`.
fn timedatectl() -> Result<String, String> {
    let output = Command::new("timedatectl")
        .args(["show", "-p", "NTPSynchronized", "--value"])
        .output()
        .map_err(|error| format!("timedatectl: {error}"))?;
    if !output.status.success() {
        return Err(format!("timedatectl: {}", output.status));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

#[cfg(test)]
mod tests;
