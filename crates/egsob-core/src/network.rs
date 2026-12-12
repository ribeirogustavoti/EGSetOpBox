// SPDX-License-Identifier: GPL-3.0-only
//! The box's own network address, shown on the test list (Chat Master D-258).

use std::net::{IpAddr, Ipv4Addr, UdpSocket};

/// A public address the kernel routes through the default route. A UDP socket is only
/// "connected" to it, which picks the source address; no packet is sent. It is in
/// TEST-NET-1 (RFC 5737), so it belongs to no one.
const ROUTE_PROBE: (Ipv4Addr, u16) = (Ipv4Addr::new(192, 0, 2, 1), 9);

/// The IPv4 address the box uses to reach the internet, or `None` without a default route.
#[must_use]
pub fn local_ipv4() -> Option<Ipv4Addr> {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    socket.connect(ROUTE_PROBE).ok()?;
    match socket.local_addr().ok()?.ip() {
        IpAddr::V4(address) if !address.is_unspecified() => Some(address),
        _ => None,
    }
}
