// SPDX-License-Identifier: GPL-3.0-only

use super::{CACHE_STEPS, UPLOAD_STEPS, step, upload_text};

#[test]
fn right_and_left_move_one_step() {
    assert_eq!(step(&CACHE_STEPS, 256, false), 384);
    assert_eq!(step(&CACHE_STEPS, 256, true), 128);
}

#[test]
fn the_ends_stay() {
    assert_eq!(step(&CACHE_STEPS, 512, false), 512);
    assert_eq!(step(&CACHE_STEPS, 128, true), 128);
}

#[test]
fn a_value_between_steps_goes_to_a_step() {
    assert_eq!(step(&UPLOAD_STEPS, 700, false), 1024);
    assert_eq!(step(&UPLOAD_STEPS, 700, true), 512);
    assert_eq!(step(&UPLOAD_STEPS, 9000, false), 5120);
}

#[test]
fn the_upload_reads_in_kb_or_mb() {
    assert_eq!(upload_text(512), "512 KB/s");
    assert_eq!(upload_text(1024), "1 MB/s");
    assert_eq!(upload_text(5120), "5 MB/s");
    assert_eq!(upload_text(1536), "1536 KB/s");
}
