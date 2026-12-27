// SPDX-License-Identifier: GPL-3.0-only
//! The atomic swap, the previous copy, the hash file, the executable bit and taking over
//! a tool directory this user cannot write in.

use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use egsob_resolver::{
    make_executable, previous_path, read_hash_file, swap_in, take_over, write_hash_file,
};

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

#[test]
fn a_read_only_tool_directory_is_taken_over_with_its_files() {
    let parent = temp_dir("take-over").unwrap();
    let dir = parent.join("deno");
    fs::create_dir(&dir).unwrap();
    fs::write(dir.join("deno"), "binary").unwrap();
    fs::set_permissions(dir.join("deno"), fs::Permissions::from_mode(0o755)).unwrap();
    fs::write(dir.join("deno.zip.sha256"), "abc123").unwrap();
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o555)).unwrap();
    let root_probe = dir.join(".root-probe");
    if fs::File::create(&root_probe).is_ok() {
        // Running as root, which can write in any folder, so there is nothing to take over.
        fs::remove_file(&root_probe).unwrap();
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o755)).unwrap();
        fs::remove_dir_all(&parent).unwrap();
        return;
    }

    take_over(&dir).unwrap();

    fs::write(dir.join("probe"), "").unwrap();
    assert_eq!(fs::read_to_string(dir.join("deno")).unwrap(), "binary");
    assert_eq!(
        fs::metadata(dir.join("deno")).unwrap().permissions().mode() & 0o777,
        0o755
    );
    assert_eq!(
        fs::read_to_string(dir.join("deno.zip.sha256")).unwrap(),
        "abc123"
    );
    let image = parent.join("deno.image");
    assert_eq!(fs::read_to_string(image.join("deno")).unwrap(), "binary");
    assert!(image.join("deno.zip.sha256").exists());
    assert!(!parent.join("deno.own").exists());
    fs::set_permissions(&image, fs::Permissions::from_mode(0o755)).unwrap();
    fs::remove_dir_all(&parent).unwrap();
}

#[test]
fn a_writable_tool_directory_stays_as_it_is() {
    let parent = temp_dir("writable").unwrap();
    let dir = parent.join("yt-dlp");
    fs::create_dir(&dir).unwrap();
    fs::write(dir.join("yt-dlp"), "binary").unwrap();

    take_over(&dir).unwrap();

    assert_eq!(fs::read_to_string(dir.join("yt-dlp")).unwrap(), "binary");
    assert!(!dir.join(".writable").exists());
    assert!(!parent.join("yt-dlp.image").exists());
    assert!(!parent.join("yt-dlp.own").exists());
    fs::remove_dir_all(&parent).unwrap();
}
