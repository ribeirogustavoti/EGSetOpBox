// SPDX-License-Identifier: GPL-3.0-only
//! The frame around Home, Live TV, Add-ons and Settings on the window (M11): the section
//! shown and the sidebar's focus, the header's title and message, and the Sources box.

use slint::{ModelRc, SharedString, VecModel};

use super::State;
use super::sidebar::Entry;
use crate::autoplay::Screen;
use crate::ui::{FrameView, Placeholder};

/// What the frame shows, kept to set the window only when it changes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Shown {
    current: usize,
    title: String,
    message: String,
    focus: Option<usize>,
    sources: [String; 2],
}

/// Shows the frame of the section on screen, when the list screen shows.
pub(super) fn show(window: &Placeholder, state: &mut State, screen: &Screen) {
    if *screen != Screen::List {
        state.frame_shown = None;
        return;
    }
    let (entry, title, message, focus) = if state.settings.is_open() {
        let entry = if state.settings.is_addons() {
            Entry::Addons
        } else {
            Entry::Settings
        };
        (
            entry,
            entry.name().to_owned(),
            state.settings.frame_message().to_owned(),
            state.sidebar.focus(),
        )
    } else if state.home.is_open() {
        let (entry, message, focus) = state.home.frame();
        (entry, entry.name().to_owned(), message, focus)
    } else {
        let title = state.groups.name().to_owned();
        (Entry::LiveTv, title, String::new(), state.sidebar.focus())
    };
    let addons = state.settings.addons_on();
    let shown = Shown {
        current: entry.index(),
        title,
        message,
        focus,
        sources: [
            count(addons, "add-on", " on"),
            count(state.channels.len(), "channel", ""),
        ],
    };
    if state.frame_shown.as_ref() != Some(&shown) {
        window.set_frame(view(&shown));
        state.frame_shown = Some(shown);
    }
}

/// The window's view of `shown`.
fn view(shown: &Shown) -> FrameView {
    let sources: Vec<SharedString> = shown.sources.iter().map(SharedString::from).collect();
    FrameView {
        title: shown.title.as_str().into(),
        message: shown.message.as_str().into(),
        current: index(shown.current),
        focused: shown.focus.is_some(),
        focus: index(shown.focus.unwrap_or_default()),
        sources: ModelRc::new(VecModel::from(sources)),
    }
}

/// `n` and `noun`, plural but for one, then `after`: `1 add-on on`, `6 channels`.
pub(super) fn count(n: usize, noun: &str, after: &str) -> String {
    let plural = if n == 1 { "" } else { "s" };
    format!("{n} {noun}{plural}{after}")
}

/// `value` as a Slint index.
fn index(value: usize) -> i32 {
    i32::try_from(value).unwrap_or_default()
}

#[cfg(test)]
mod tests;
