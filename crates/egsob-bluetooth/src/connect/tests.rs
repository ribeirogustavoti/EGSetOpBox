// SPDX-License-Identifier: GPL-3.0-only
//! Speaker addresses.

use super::parse;

#[test]
fn an_address_is_six_hex_bytes() {
    let address = parse("aa:bb:cc:dd:ee:0f").unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(address.to_string(), "AA:BB:CC:DD:EE:0F");
}

#[test]
fn anything_else_is_refused() {
    for text in ["", "AA:BB:CC", "speaker", "GG:BB:CC:DD:EE:FF"] {
        let error = parse(text).err().map(|error| error.what);
        assert_eq!(error.as_deref(), Some("address"), "{text}");
    }
}
