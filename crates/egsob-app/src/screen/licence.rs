// SPDX-License-Identifier: GPL-3.0-only
//! Google's licence for the Widevine module (Chat Master D-350, D-356): asked before the first
//! protected channel plays. `I accept` downloads the module and then plays the channel;
//! `Cancel` returns to the list. Writes `widevine: licence shown`, `widevine: licence accepted`
//! and `widevine: installed`.

use std::time::Instant;

use egsob_core::{
    Action, Playback, Task, TestSource, fetch_widevine_licence, install_widevine, log,
    widevine_needs_licence,
};

use super::State;
use crate::autoplay::{Report, Screen};
use crate::loader::Loader;
use crate::ui::{LicenceView, Placeholder};

/// The channel that waits for the licence, and how far that is.
#[derive(Debug)]
pub(super) struct Licence {
    source: TestSource,
    step: Step,
}

#[derive(Debug)]
enum Step {
    /// Google is asked for its text.
    Reading(Task<String>),
    Asking(Question),
    /// Accepted; the text stays on screen.
    Installing(Question, Task<()>),
}

/// The text with its two buttons; the focus starts on `Cancel`, so that a second press of OK
/// on the channel accepts nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Question {
    text: String,
    accept: bool,
}

/// `source` when it can be played now. Otherwise it waits for the licence in `state`, and
/// what plays is stopped.
pub(super) fn ask_first(
    state: &mut State,
    playback: Playback,
    source: TestSource,
) -> Option<TestSource> {
    state.licence = None;
    if !source.uses_widevine() || !widevine_needs_licence() {
        return Some(source);
    }
    state.loader = Loader::default();
    if let Err(error) = playback.stop() {
        log::warn(&format!("stop: {error}"));
    }
    state.licence = Some(Licence {
        source,
        step: Step::Reading(fetch_widevine_licence()),
    });
    None
}

/// What is left of `action` for the other screens: the question takes the arrows and OK;
/// Back and OK on `Cancel` both leave as Back.
pub(super) fn act(licence: &mut Option<Licence>, action: Action) -> Option<Action> {
    let Some(open) = licence else {
        return Some(action);
    };
    match (&mut open.step, action) {
        (Step::Asking(question), Action::Left | Action::Right) => {
            question.accept = action == Action::Left;
            None
        }
        (Step::Asking(question), Action::Ok) if question.accept => {
            log::info("widevine: licence accepted");
            let install = install_widevine(question.text.clone());
            open.step = Step::Installing(question.clone(), install);
            None
        }
        (Step::Asking(_), Action::Ok) | (_, Action::Back | Action::Stop) => {
            *licence = None;
            Some(Action::Back)
        }
        (_, Action::ChannelUp | Action::ChannelDown) => Some(action),
        _ => None,
    }
}

/// The mouse is over button `index` (D-251).
pub(super) fn hover(licence: &mut Option<Licence>, index: i32) {
    if let Some(Licence {
        step: Step::Asking(question),
        ..
    }) = licence
    {
        question.accept = index == 0;
    }
}

/// Shows the text once it is there, and plays the channel once the module is installed; the
/// error screen tells what failed, and the journal why.
pub(super) fn tick(state: &mut State, playback: Playback, now: Instant) {
    if state.autoplay.screen(now) != Screen::Splash {
        state.licence = None;
    }
    let Some(licence) = &mut state.licence else {
        return;
    };
    let failure = match &licence.step {
        Step::Asking(_) => return,
        Step::Reading(task) => match task.poll() {
            None => return,
            Some(Ok(text)) => {
                log::info("widevine: licence shown");
                let accept = false;
                licence.step = Step::Asking(Question { text, accept });
                return;
            }
            Some(Err(error)) => {
                log::warn(&format!("widevine: licence: {error}"));
                "Google's licence for Widevine could not be read".to_owned()
            }
        },
        Step::Installing(_, task) => match task.poll() {
            None => return,
            Some(Ok(())) => {
                log::info("widevine: installed");
                let source = licence.source.clone();
                state.licence = None;
                let title = state.autoplay.title();
                let Err(reason) = state.loader.start(title, source, playback) else {
                    return;
                };
                reason
            }
            Some(Err(error)) => {
                log::warn(&format!("widevine: install: {error}"));
                "Google's Widevine module could not be installed".to_owned()
            }
        },
    };
    state.licence = None;
    state.autoplay.report(Report::Failed(failure), now);
}

/// Whether the question shows: it is open and its text is there.
pub(super) fn is_shown(licence: Option<&Licence>) -> bool {
    matches!(
        licence.map(|licence| &licence.step),
        Some(Step::Asking(_) | Step::Installing(..))
    )
}

/// Shows the question, if it is open and its text is there.
pub(super) fn show(window: &Placeholder, state: &State) {
    let view = match state.licence.as_ref().map(|licence| &licence.step) {
        None | Some(Step::Reading(_)) => LicenceView::default(),
        Some(Step::Asking(question) | Step::Installing(question, _)) => LicenceView {
            visible: true,
            channel: state.autoplay.title().into(),
            text: question.text.trim().into(),
            focus: i32::from(!question.accept),
            installing: matches!(
                state.licence,
                Some(Licence {
                    step: Step::Installing(..),
                    ..
                })
            ),
        },
    };
    window.set_licence(view);
}

#[cfg(test)]
mod tests;
