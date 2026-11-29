// SPDX-License-Identifier: GPL-3.0-only
//! Published checksums and file hashes (no network).

use std::fs;

use egsob_resolver::{published_sha256, sha256_of_file};

const HASH_A: &str = "a3f1c0ffee0123456789abcdef0123456789abcdef0123456789abcdef012345";
const HASH_B: &str = "B3F1C0FFEE0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF012345";

#[test]
fn finds_the_hash_of_one_file_in_gnu_sums() {
    let sums = format!("{HASH_A}  yt-dlp_linux\n{HASH_B}  yt-dlp_linux_aarch64\n");
    assert_eq!(
        published_sha256(&sums, "yt-dlp_linux").as_deref(),
        Some(HASH_A)
    );
    let aarch64 = published_sha256(&sums, "yt-dlp_linux_aarch64").unwrap();
    assert_eq!(aarch64, HASH_B.to_ascii_lowercase());
}

#[test]
fn accepts_the_binary_marker_and_rejects_bad_lines() {
    let sums = format!("{HASH_A} *deno.zip\nnot-a-hash  other.zip\n");
    assert_eq!(published_sha256(&sums, "deno.zip").as_deref(), Some(HASH_A));
    assert_eq!(published_sha256(&sums, "other.zip"), None);
    assert_eq!(published_sha256(&sums, "missing"), None);
}

#[test]
fn hashes_a_file() {
    let dir = std::env::temp_dir().join(format!("egsob-fetch-test-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("abc.txt");
    fs::write(&path, "abc").unwrap();
    let expected = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    assert_eq!(sha256_of_file(&path).unwrap(), expected);
    fs::remove_dir_all(&dir).unwrap();
}
