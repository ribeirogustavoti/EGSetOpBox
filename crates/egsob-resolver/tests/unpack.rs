// SPDX-License-Identifier: GPL-3.0-only
//! Taking one file out of a zip archive.

use std::error::Error;
use std::fs;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};

use egsob_resolver::{MAX_UNPACKED, extract_all, extract_file};
use zip::write::SimpleFileOptions;

fn temp_dir(name: &str) -> io::Result<PathBuf> {
    let dir = std::env::temp_dir().join(format!("egsob-unpack-{name}-{}", std::process::id()));
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

fn write_zip(path: &Path) -> Result<(), Box<dyn Error>> {
    let mut zip = zip::ZipWriter::new(fs::File::create(path)?);
    zip.start_file("deno", SimpleFileOptions::default())?;
    zip.write_all(b"#!/bin/sh\necho deno\n")?;
    zip.finish()?;
    Ok(())
}

#[test]
fn extracts_one_entry() {
    let dir = temp_dir("ok").unwrap();
    let archive = dir.join("deno.zip");
    write_zip(&archive).unwrap();
    let dest = dir.join("deno.new");
    extract_file(&archive, "deno", &dest).unwrap();
    assert_eq!(fs::read(&dest).unwrap(), b"#!/bin/sh\necho deno\n");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn reports_a_missing_entry_and_a_broken_archive() {
    let dir = temp_dir("bad").unwrap();
    let archive = dir.join("deno.zip");
    write_zip(&archive).unwrap();
    let error = extract_file(&archive, "other", &dir.join("x")).unwrap_err();
    assert!(error.to_string().starts_with("unzip "), "{error}");
    let broken = dir.join("broken.zip");
    fs::write(&broken, "not a zip").unwrap();
    assert!(extract_file(&broken, "deno", &dir.join("y")).is_err());
    fs::remove_dir_all(&dir).unwrap();
}

fn write_files(path: &Path, files: &[(&str, &[u8])]) -> Result<(), Box<dyn Error>> {
    let mut zip = zip::ZipWriter::new(fs::File::create(path)?);
    for (name, data) in files {
        zip.start_file(*name, SimpleFileOptions::default())?;
        zip.write_all(data)?;
    }
    zip.finish()?;
    Ok(())
}

#[test]
fn extracts_every_file_into_a_new_folder() {
    let dir = temp_dir("all").unwrap();
    let archive = dir.join("addon.zip");
    write_files(
        &archive,
        &[
            ("manifest.toml", b"[addon]\n"),
            ("lib/main.rhai", b"fn a() {}\n"),
        ],
    )
    .unwrap();
    let dest = dir.join("addon");
    let _ = fs::remove_dir_all(&dest);
    extract_all(&archive, &dest).unwrap();
    assert_eq!(fs::read(dest.join("manifest.toml")).unwrap(), b"[addon]\n");
    assert_eq!(
        fs::read(dest.join("lib/main.rhai")).unwrap(),
        b"fn a() {}\n"
    );
    assert!(extract_all(&archive, &dest).is_err(), "the folder exists");
    fs::remove_dir_all(dir).ok();
}

#[test]
fn a_name_outside_the_folder_or_too_many_bytes_fail() {
    let dir = temp_dir("unsafe").unwrap();
    let outside = dir.join("outside.zip");
    write_files(&outside, &[("../evil", b"x")]).unwrap();
    let error = extract_all(&outside, &dir.join("a")).unwrap_err();
    assert!(
        error.to_string().ends_with("../evil leaves the folder"),
        "{error}"
    );
    assert!(!dir.join("evil").exists());
    let big = dir.join("big.zip");
    let data = vec![0_u8; usize::try_from(MAX_UNPACKED).unwrap() + 1];
    write_files(&big, &[("big", &data)]).unwrap();
    let error = extract_all(&big, &dir.join("b")).unwrap_err();
    assert!(error.to_string().ends_with("bytes"), "{error}");
    fs::remove_dir_all(dir).ok();
}
