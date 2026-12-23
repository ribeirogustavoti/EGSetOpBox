// SPDX-License-Identifier: GPL-3.0-only
//! How a Bluetooth failure reads.

use egsob_bluetooth::BluetoothError;

#[test]
fn a_failure_names_what_was_done() {
    let error = BluetoothError {
        what: "open".to_owned(),
        message: "no adapter".to_owned(),
    };
    assert_eq!(error.to_string(), "open: no adapter");
}
