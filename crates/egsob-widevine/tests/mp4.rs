// SPDX-License-Identifier: GPL-3.0-only
//! The init segment made clear, on boxes built here.

mod support;

use egsob_widevine::mp4::{boxes, clear_init};
use support::mp4_box;

const WIDEVINE: [u8; 16] = [
    0xed, 0xef, 0x8b, 0xa9, 0x79, 0xd6, 0x4a, 0xce, 0xa3, 0xc8, 0x27, 0xdc, 0xd5, 0x1d, 0x21, 0xed,
];

/// An init segment with one encrypted video entry, for the `tenc` content given.
fn init(scheme: [u8; 4], tenc: &[u8]) -> Vec<u8> {
    let schm = mp4_box(*b"schm", &[&[0; 4][..], &scheme, &[0; 4]].concat());
    let defaults = mp4_box(*b"schi", &mp4_box(*b"tenc", tenc));
    let sinf = mp4_box(
        *b"sinf",
        &[mp4_box(*b"frma", b"avc1"), schm, defaults].concat(),
    );
    let entry = mp4_box(
        *b"encv",
        &[vec![0; 78], mp4_box(*b"avcC", &[1]), sinf].concat(),
    );
    let stsd = mp4_box(*b"stsd", &[vec![0; 8], entry].concat());
    let trak = [*b"stbl", *b"minf", *b"mdia", *b"trak"]
        .into_iter()
        .fold(stsd, |inner, kind| mp4_box(kind, &inner));
    let pssh = mp4_box(
        *b"pssh",
        &[&[0; 4][..], &WIDEVINE, &[0, 0, 0, 1, 9]].concat(),
    );
    [
        mp4_box(*b"ftyp", b"iso6"),
        mp4_box(*b"moov", &[trak, pssh].concat()),
    ]
    .concat()
}

fn has(data: &[u8], text: &[u8]) -> bool {
    data.windows(text.len()).any(|window| window == text)
}

#[test]
fn an_encrypted_init_segment_becomes_clear() {
    let tenc = [&[0, 0, 0, 0, 0, 0, 1, 8][..], &[7; 16]].concat();
    let mut data = init(*b"cenc", &tenc);
    let size = data.len();
    let protection = clear_init(&mut data).unwrap();
    assert_eq!(protection.scheme, "cenc");
    assert_eq!(protection.key_id, [7; 16]);
    assert_eq!((protection.iv_size, protection.pattern), (8, (0, 0)));
    assert_eq!(protection.pssh.unwrap().last(), Some(&9));
    assert_eq!(data.len(), size);
    assert!(has(&data, b"avc1") && has(&data, b"avcC"));
    assert!(!has(&data, b"encv") && !has(&data, b"sinf") && !has(&data, b"pssh"));
}

#[test]
fn a_pattern_and_a_constant_iv_are_read() {
    let tenc = [&[1, 0, 0, 0, 0, 0x19, 1, 0][..], &[7; 16], &[16], &[5; 16]].concat();
    let protection = clear_init(&mut init(*b"cbcs", &tenc)).unwrap();
    assert_eq!(protection.scheme, "cbcs");
    assert_eq!(protection.pattern, (1, 9));
    assert_eq!(protection.constant_iv, [5; 16]);
}

#[test]
fn a_clear_init_segment_stays_as_it_is() {
    let stsd = mp4_box(
        *b"stsd",
        &[vec![0; 8], mp4_box(*b"avc1", &[0; 78])].concat(),
    );
    let mut data = mp4_box(*b"moov", &stsd);
    let before = data.clone();
    assert_eq!(clear_init(&mut data).unwrap().pssh, None);
    assert_eq!(data, before);
}

#[test]
fn damaged_boxes_are_an_error() {
    assert!(boxes(&[0, 0, 0, 9, b'm', b'o', b'o', b'v'], 0, 8).is_err());
    assert!(boxes(&[0, 0, 0, 2, b'm', b'o', b'o', b'v'], 0, 8).is_err());
    assert!(boxes(&[0, 0, 0], 0, 3).is_err());
    let mut cut = init(*b"cenc", &[0; 4]);
    assert!(clear_init(&mut cut).is_err());
}
