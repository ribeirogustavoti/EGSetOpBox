// SPDX-License-Identifier: GPL-3.0-only
//! A segment's encrypted samples and the segment index, on boxes built here.

mod support;

use egsob_widevine::mp4::Protection;
use egsob_widevine::mp4::segment::{encrypted_samples, segment_ranges};
use support::mp4_box;

/// A segment with two samples of 5 and 3 bytes; `senc` is the encryption box's content.
fn segment(senc: Option<&[u8]>) -> Vec<u8> {
    let tfhd = mp4_box(*b"tfhd", &[0, 2, 0, 0, 0, 0, 0, 1]);
    let run = |start: u8| {
        let mut body = vec![0, 0, 2, 1, 0, 0, 0, 2, 0, 0, 0, start];
        body.extend([0, 0, 0, 5, 0, 0, 0, 3]);
        mp4_box(*b"trun", &body)
    };
    let moof = |start| {
        let encryption = senc.map_or_default(|body| mp4_box(*b"senc", body));
        let traf = [tfhd.clone(), run(start), encryption].concat();
        mp4_box(*b"moof", &mp4_box(*b"traf", &traf))
    };
    let start = u8::try_from(moof(0).len() + 8).unwrap_or(0);
    [moof(start), mp4_box(*b"mdat", b"helloyou")].concat()
}

fn protection(iv_size: usize) -> Protection {
    Protection {
        iv_size,
        constant_iv: vec![9; 16],
        ..Protection::default()
    }
}

#[test]
fn samples_have_their_bytes_iv_and_parts() {
    let first = [&[1; 8][..], &[0, 1, 0, 2, 0, 0, 0, 3]].concat();
    let second = [&[2; 8][..], &[0, 1, 0, 0, 0, 0, 0, 3]].concat();
    let senc = [&[0, 0, 0, 2, 0, 0, 0, 2][..], &first, &second].concat();
    let mut data = segment(Some(&senc));
    let samples = encrypted_samples(&mut data, &protection(8)).unwrap();
    assert_eq!(samples.len(), 2);
    assert_eq!(&data[samples[0].bytes.clone()], b"hello");
    assert_eq!(&data[samples[1].bytes.clone()], b"you");
    assert_eq!(
        samples[0].iv,
        [1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0]
    );
    assert_eq!(samples[0].parts, [(2, 3)]);
    assert_eq!(samples[1].parts, [(0, 3)]);
    assert!(!data.windows(4).any(|window| window == b"senc"));
}

#[test]
fn samples_can_share_the_constant_iv() {
    let mut data = segment(Some(&[0, 0, 0, 0, 0, 0, 0, 2]));
    let samples = encrypted_samples(&mut data, &protection(0)).unwrap();
    assert_eq!(samples[1].iv, [9; 16]);
    assert_eq!(samples[1].parts, []);
}

#[test]
fn a_clear_segment_has_no_encrypted_samples() {
    let mut data = segment(None);
    let before = data.clone();
    let samples = encrypted_samples(&mut data, &protection(8)).unwrap();
    assert_eq!(samples, []);
    assert_eq!(data, before);
}

#[test]
fn damaged_segments_are_an_error() {
    let one_of_two = [&[0, 0, 0, 0, 0, 0, 0, 1][..], &[1; 8]].concat();
    assert!(encrypted_samples(&mut segment(Some(&one_of_two)), &protection(8)).is_err());
    let cut = [&[0, 0, 0, 0, 0, 0, 0, 2][..], &[1; 8]].concat();
    assert!(encrypted_samples(&mut segment(Some(&cut)), &protection(8)).is_err());
    let whole = [&[0, 0, 0, 0, 0, 0, 0, 2][..], &[1; 16]].concat();
    let mut short = segment(Some(&whole));
    short.truncate(short.len() - 1);
    assert!(encrypted_samples(&mut short, &protection(8)).is_err());
}

#[test]
fn the_index_lists_the_segments() {
    let entry = |size: u8| [&[0, 0, 0, size][..], &[0; 8]].concat();
    let body = |count: u8| {
        let head = [&[0; 19][..], &[4, 0, 0, 0, count]].concat();
        [head, entry(10), entry(20)].concat()
    };
    let index = mp4_box(*b"sidx", &body(2));
    let ranges = segment_ranges(&index, 100).unwrap();
    assert_eq!(ranges, [(104, 113), (114, 133)]);
    assert!(segment_ranges(&mp4_box(*b"sidx", &body(3)), 100).is_err());
    assert!(segment_ranges(&mp4_box(*b"free", &[]), 100).is_err());
}
