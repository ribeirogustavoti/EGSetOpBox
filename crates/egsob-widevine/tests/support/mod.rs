// SPDX-License-Identifier: GPL-3.0-only
//! Builds MP4 boxes for the tests.

/// The box `kind` with the content `body`.
pub fn mp4_box(kind: [u8; 4], body: &[u8]) -> Vec<u8> {
    let size = u32::try_from(body.len() + 8).unwrap_or(0);
    [&size.to_be_bytes()[..], &kind, body].concat()
}
