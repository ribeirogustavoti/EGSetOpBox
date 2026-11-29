// SPDX-License-Identifier: GPL-3.0-only
//! Taking one file out of a zip archive.

use std::error::Error;
use std::fs;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};

use egsob_resolver::extract_file;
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
