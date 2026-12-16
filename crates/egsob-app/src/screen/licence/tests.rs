// SPDX-License-Identifier: GPL-3.0-only
//! The keys on the licence question. `I accept` itself downloads, so it is not pressed here.

use egsob_core::{Action, TestSource};

use super::{Licence, Question, Step, act, hover};

fn asking() -> Licence {
    Licence {
        source: TestSource::Url("https://a/v".to_owned()),
        step: Step::Asking(Question {
            text: "You may not.".to_owned(),
            accept: false,
        }),
    }
}

fn accepts(licence: Option<&Licence>) -> bool {
    matches!(licence, Some(Licence { step: Step::Asking(question), .. }) if question.accept)
}

#[test]
fn ok_right_after_the_channel_accepts_nothing() {
    let mut licence = Some(asking());
    assert_eq!(act(&mut licence, Action::Ok), Some(Action::Back));
    assert!(licence.is_none());
}

#[test]
fn left_and_right_and_the_mouse_move_the_focus() {
    let mut licence = Some(asking());
    assert_eq!(act(&mut licence, Action::Left), None);
    assert!(accepts(licence.as_ref()));
    assert_eq!(act(&mut licence, Action::Right), None);
    assert!(!accepts(licence.as_ref()));
    hover(&mut licence, 0);
    assert!(accepts(licence.as_ref()));
}

#[test]
fn back_and_stop_leave_and_the_channel_keys_move_on() {
    for action in [Action::Back, Action::Stop] {
        let mut licence = Some(asking());
        assert_eq!(act(&mut licence, action), Some(Action::Back));
        assert!(licence.is_none());
    }
    let mut licence = Some(asking());
    for action in [Action::ChannelUp, Action::ChannelDown] {
        assert_eq!(act(&mut licence, action), Some(action));
    }
    assert_eq!(act(&mut licence, Action::PlayPause), None);
}

#[test]
fn without_a_question_every_action_passes() {
    assert_eq!(act(&mut None, Action::Ok), Some(Action::Ok));
}
