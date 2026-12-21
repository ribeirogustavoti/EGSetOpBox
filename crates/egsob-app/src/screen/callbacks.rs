// SPDX-License-Identifier: GPL-3.0-only
//! The window's callbacks: keys, the TV remote, number keys, the mouse and typing, each
//! acting on the shared state and showing the result at once (Chat Master D-248, D-251,
//! D-269, D-270, D-307); each key's action is written to the journal with where it came from
//! (D-436).

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use egsob_core::{Action, Playback, Remote, RemoteEvent};
use slint::ComponentHandle;

use super::{State, home_screen, keys, licence, list_screen, on_key, on_remote, refresh, sections};
use crate::ui::{AddonsMouse, LicenceButtons, Placeholder};

/// Connects the window's callbacks to `state`, `playback` and the TV `remote`.
pub(super) fn connect(
    window: &Placeholder,
    state: &Rc<RefCell<State>>,
    playback: Playback,
    remote: Remote,
) {
    let key_state = Rc::clone(state);
    let key_window = window.as_weak();
    window.on_action(move |key| {
        let state = &mut key_state.borrow_mut();
        keys::log_key(keys::action(key), "keyboard");
        on_key(state, playback, keys::action(key));
        refresh(&key_window, state);
    });
    let click_state = Rc::clone(state);
    let click_window = window.as_weak();
    window.on_click(move |key| {
        let state = &mut click_state.borrow_mut();
        keys::log_key(keys::action(key), "mouse");
        on_key(state, playback, keys::action(key));
        refresh(&click_window, state);
    });
    let remote_state = Rc::clone(state);
    let remote_window = window.as_weak();
    window.on_remote(move || {
        let state = &mut remote_state.borrow_mut();
        while let Some(event) = remote.try_next() {
            if let RemoteEvent::Action(action) = event {
                keys::log_key(Some(action), "remote");
            }
            on_remote(state, playback, event);
        }
        refresh(&remote_window, state);
    });
    let digit_state = Rc::clone(state);
    let digit_window = window.as_weak();
    window.on_digit(move |digit| {
        let state = &mut digit_state.borrow_mut();
        let digit = u8::try_from(digit).unwrap_or_default();
        keys::log_key(Some(Action::Digit(digit)), "keyboard");
        on_key(state, playback, Some(Action::Digit(digit)));
        refresh(&digit_window, state);
    });
    let pointer_state = Rc::clone(state);
    window.on_pointer_moved(move || pointer_state.borrow_mut().pointer.moved(Instant::now()));
    let hover_state = Rc::clone(state);
    let hover_window = window.as_weak();
    window.on_list_hover(move |row| {
        let state = &mut hover_state.borrow_mut();
        list_screen::on_hover(state, row);
        refresh(&hover_window, state);
    });
    let sidebar_state = Rc::clone(state);
    let sidebar_window = window.as_weak();
    window.on_sidebar_hover(move |index| {
        let state = &mut sidebar_state.borrow_mut();
        sections::hover(state, index);
        refresh(&sidebar_window, state);
    });
    on_settings_hover(window, state);
    on_entry_input(window, state);
    let button_state = Rc::clone(state);
    let button_window = window.as_weak();
    let buttons = window.global::<LicenceButtons>();
    buttons.on_hovered(move |index| {
        let state = &mut button_state.borrow_mut();
        licence::hover(&mut state.licence, index);
        refresh(&button_window, state);
    });
    let pick_state = Rc::clone(state);
    let pick_window = window.as_weak();
    buttons.on_picked(move |index| {
        let state = &mut pick_state.borrow_mut();
        licence::hover(&mut state.licence, index);
        keys::log_key(Some(Action::Ok), "mouse");
        on_key(state, playback, Some(Action::Ok));
        refresh(&pick_window, state);
    });
}

/// The mouse over a category or a row of the settings screen, or over a row of the Add-ons
/// page or its trash, focuses it (D-251, D-269, D-402).
fn on_settings_hover(window: &Placeholder, state: &Rc<RefCell<State>>) {
    let category_state = Rc::clone(state);
    let category_window = window.as_weak();
    window.on_settings_category_hover(move |index| {
        let state = &mut category_state.borrow_mut();
        state.sidebar.clear();
        state.settings.hover_category(index);
        refresh(&category_window, state);
    });
    let row_state = Rc::clone(state);
    let row_window = window.as_weak();
    window.on_settings_row_hover(move |row| {
        let state = &mut row_state.borrow_mut();
        state.sidebar.clear();
        state.settings.hover_row(row);
        refresh(&row_window, state);
    });
    let addon_state = Rc::clone(state);
    let addon_window = window.as_weak();
    (window.global::<AddonsMouse>()).on_hovered(move |row, on_trash| {
        let state = &mut addon_state.borrow_mut();
        state.sidebar.clear();
        state.settings.hover_addon(row, on_trash);
        refresh(&addon_window, state);
    });
}

/// A USB keyboard types on the text-entry screen, and the mouse over a key focuses it
/// (D-251, D-270): the settings' screen while they are open, else Home's (D-342).
fn on_entry_input(window: &Placeholder, state: &Rc<RefCell<State>>) {
    let typed_state = Rc::clone(state);
    let typed_window = window.as_weak();
    window.on_typed(move |text| {
        let state = &mut typed_state.borrow_mut();
        if state.settings.is_open() {
            state.settings.typed(&text);
        } else {
            home_screen::typed(state, &text);
        }
        refresh(&typed_window, state);
    });
    let hover_state = Rc::clone(state);
    let hover_window = window.as_weak();
    window.on_entry_key_hover(move |index| {
        let state = &mut hover_state.borrow_mut();
        if state.settings.is_open() {
            state.settings.hover_key(index);
        } else {
            home_screen::hover_key(state, index);
        }
        refresh(&hover_window, state);
    });
}
