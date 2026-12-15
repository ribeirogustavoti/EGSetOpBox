// SPDX-License-Identifier: GPL-3.0-only
//! Frames left out.

use super::leave_out;

#[test]
fn a_frame_left_out_is_filler_data_of_the_same_size() {
    let mut frame = [1; 9];
    leave_out(&mut frame);
    assert_eq!(frame, [0, 0, 0, 5, 12, 0xff, 0xff, 0xff, 0x80]);
}

#[test]
fn a_tiny_frame_does_not_fail() {
    for size in 0..6 {
        leave_out(&mut vec![1; size]);
    }
}
