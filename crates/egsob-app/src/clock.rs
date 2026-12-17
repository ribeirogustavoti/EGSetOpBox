// SPDX-License-Identifier: GPL-3.0-only
//! The clock and the date in the header (Chat Master D-126; the date from M11), in the
//! system time zone.

use chrono::{Datelike, Local, NaiveDate};

/// Local wall-clock time as `HH:MM` (24-hour).
pub fn clock_text() -> String {
    Local::now().format("%H:%M").to_string()
}

/// Today's date under the clock, e.g. `THU 17 DEC`.
pub fn date_text() -> String {
    date_of(Local::now().date_naive())
}

/// `date` as the header shows it: weekday, day and month, in English capitals.
fn date_of(date: NaiveDate) -> String {
    let weekday = date.weekday().to_string().to_uppercase();
    let month = MONTHS[usize::try_from(date.month0()).unwrap_or_default() % 12];
    format!("{weekday} {} {month}", date.day())
}

/// The months' short names, January first.
const MONTHS: [&str; 12] = [
    "JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT", "NOV", "DEC",
];

#[cfg(test)]
mod tests;
