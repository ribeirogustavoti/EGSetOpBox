// SPDX-License-Identifier: GPL-3.0-only
//! The atomic swap, the previous copy, the hash file and the executable bit.

use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use egsob_resolver::{make_executable, previous_path, read_hash_file, swap_in, write_hash_file};

fn temp_dir(name: &str) -> io::Result<PathBuf> {
    let dir = std::env::temp_dir().join(format!("egsob-install-{name}-{}", std::process::id()));
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

#[test]
fn previous_copy_sits_next_to_the_current_one() {
    let current = Path::new("/var/lib/egsob/yt-dlp/yt-dlp");
    assert_eq!(
        previous_path(current),
        Path::new("/var/lib/egsob/yt-dlp/yt-dlp.previous")
    );
}

#[test]
fn first_swap_installs_and_later_swaps_keep_one_previous() {
    let dir = temp_dir("swap").unwrap();
    let current = dir.join("yt-dlp");
    let new = dir.join("yt-dlp.new");
    for version in ["1", "2", "3"] {
        fs::write(&new, version).unwrap();
        swap_in(&new, &current).unwrap();
    }
    assert_eq!(fs::read_to_string(&current).unwrap(), "3");
    assert_eq!(fs::read_to_string(previous_path(&current)).unwrap(), "2");
    assert!(!new.exists());
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn hash_file_round_trip_and_executable_bit() {
    let dir = temp_dir("hash").unwrap();
    let hash_file = dir.join("deno.zip.sha256");
    assert_eq!(read_hash_file(&hash_file).unwrap(), None);
    write_hash_file(&hash_file, "abc123").unwrap();
    assert_eq!(
        read_hash_file(&hash_file).unwrap().as_deref(),
        Some("abc123")
    );
    let tool = dir.join("deno");
    fs::write(&tool, "").unwrap();
    make_executable(&tool).unwrap();
    assert_eq!(
        fs::metadata(&tool).unwrap().permissions().mode() & 0o777,
        0o755
    );
    fs::remove_dir_all(&dir).unwrap();
}
