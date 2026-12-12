// SPDX-License-Identifier: GPL-3.0-only
//! Tests for the CEC inputs (Chat Master D-247, D-249).

use egsob_input::CecInput;

#[test]
fn user_control_pressed_is_a_key() {
    assert_eq!(
        CecInput::from_message(0x44, &[0x00]),
        Some(CecInput::Key(0x00))
    );
    assert_eq!(
        CecInput::from_message(0x44, &[0x0d, 0x01]),
        Some(CecInput::Key(0x0d))
    );
}

#[test]
fn user_control_pressed_without_a_code_is_ignored() {
    assert_eq!(CecInput::from_message(0x44, &[]), None);
}

#[test]
fn standby_is_standby() {
    assert_eq!(CecInput::from_message(0x36, &[]), Some(CecInput::Standby));
}

#[test]
fn other_messages_are_ignored() {
    assert_eq!(CecInput::from_message(0x45, &[]), None);
    assert_eq!(CecInput::from_message(0x82, &[0x00, 0x00]), None);
    assert_eq!(CecInput::from_message(0x04, &[]), None);
}

#[test]
fn a_claimed_address_gives_physical_and_logical() {
    assert_eq!(
        CecInput::from_state(0x1000, 0x0010),
        CecInput::Claimed {
            physical: 0x1000,
            logical: 4
        }
    );
    assert_eq!(
        CecInput::from_state(0x2000, 0x0110),
        CecInput::Claimed {
            physical: 0x2000,
            logical: 4
        }
    );
}

#[test]
fn no_address_is_unclaimed() {
    assert_eq!(CecInput::from_state(0x1000, 0), CecInput::Unclaimed);
    assert_eq!(CecInput::from_state(0xffff, 0x0010), CecInput::Unclaimed);
}
