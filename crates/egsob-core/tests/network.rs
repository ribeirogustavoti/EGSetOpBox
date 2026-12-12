// SPDX-License-Identifier: GPL-3.0-only
//! The box's IPv4 address (Chat Master D-258).

use egsob_core::local_ipv4;

#[test]
fn the_address_is_never_unspecified_or_loopback() {
    if let Some(address) = local_ipv4() {
        assert!(!address.is_unspecified());
        assert!(!address.is_loopback());
    }
}
