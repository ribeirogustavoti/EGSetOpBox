// SPDX-License-Identifier: GPL-3.0-only
//! What the screen shows, by name, for the journal (Chat Master D-436): `screen: <name>`
//! each time it changes.

use egsob_core::log;

use super::sidebar::Entry;
use super::{State, licence};
use crate::autoplay::Screen;

/// The name of what `screen` shows with `state`.
pub(super) fn name(state: &State, screen: &Screen) -> &'static str {
    match screen {
        Screen::Splash => "splash",
        Screen::Video if state.guide_grid.is_some() => "guide",
        Screen::Video => "video",
        Screen::Error { .. } => "error",
        Screen::List => over_list(state),
    }
}

/// What shows on the list screen: a screen over the sections, or a section.
fn over_list(state: &State) -> &'static str {
    if licence::is_shown(state.licence.as_ref()) {
        return "licence";
    }
    if state.settings.is_typing() || state.home.is_typing() {
        return "entry";
    }
    if state.guide_grid.is_some() {
        return "guide";
    }
    if state.settings.is_open() {
        return if state.settings.is_addons() {
            "add-ons"
        } else {
            "settings"
        };
    }
    if !state.home.is_open() {
        return "live tv";
    }
    if state.home.shows_details() {
        return "details";
    }
    section(state.home.frame().0)
}

/// The name of Home's section `entry`.
fn section(entry: Entry) -> &'static str {
    match entry {
        Entry::Movies => "movies",
        Entry::Series => "series",
        Entry::Search => "search",
        _ => "home",
    }
}

/// Writes `screen: <name>` when `name` is not the `last` one written, and keeps it.
pub(super) fn log(last: &mut Option<&'static str>, name: &'static str) {
    if *last != Some(name) {
        log::info(&format!("screen: {name}"));
        *last = Some(name);
    }
}

#[cfg(test)]
mod tests;
