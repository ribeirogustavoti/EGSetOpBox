// SPDX-License-Identifier: GPL-3.0-only
//! Downloading and unpacking an add-on's package, from a small server here (Chat Master
//! D-369).

use std::error::Error;
use std::fmt::Write as _;
use std::fs;
use std::io::{BufRead, BufReader, Cursor, Write as _};
use std::net::TcpListener;
use std::path::PathBuf;
use std::thread;
use std::time::Duration;

use egsob_resolver::{AddonRelease, fetch_addon};
use sha2::{Digest, Sha256};
use zip::write::SimpleFileOptions;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

const TIME: Duration = Duration::from_secs(5);

fn package() -> Result<Vec<u8>> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    zip.start_file("manifest.toml", SimpleFileOptions::default())?;
    zip.write_all(b"[addon]\n")?;
    zip.start_file("main.rhai", SimpleFileOptions::default())?;
    zip.write_all(b"fn a() {}\n")?;
    Ok(zip.finish()?.into_inner())
}

/// Serves `file` at every path; returns the base URL, ending with `/`.
fn serve(file: Vec<u8>) -> Result<String> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let base = format!("http://{}/", listener.local_addr()?);
    thread::spawn(move || {
        for connection in listener.incoming().flatten() {
            let lines = BufReader::new(&connection)
                .lines()
                .map_while(std::result::Result::ok);
            let _: Vec<String> = lines.take_while(|line| !line.is_empty()).collect();
            let head = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                file.len()
            );
            (&connection)
                .write_all(&[head.as_bytes(), &file].concat())
                .ok();
        }
    });
    Ok(base)
}

fn sha256(data: &[u8]) -> String {
    (Sha256::digest(data).iter()).fold(String::new(), |mut hex, byte| {
        let _ = write!(hex, "{byte:02x}");
        hex
    })
}

fn dir(name: &str) -> Result<PathBuf> {
    let dir = std::env::temp_dir().join(format!("egsob-addon-fetch-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

fn release(sha256: String) -> AddonRelease {
    AddonRelease {
        id: "x.tv".to_owned(),
        version: "1.1.0".to_owned(),
        file: "x.tv-1.1.0.zip".to_owned(),
        sha256,
    }
}

#[test]
fn a_package_is_checked_and_unpacked_and_its_zip_removed() -> Result<()> {
    let data = package()?;
    let base = serve(data.clone())?;
    let dir = dir("good")?;
    let dest = dir.join("x.tv");
    fetch_addon(&base, &release(sha256(&data)), &dest, TIME)?;
    assert_eq!(fs::read(dest.join("main.rhai"))?, b"fn a() {}\n");
    assert!(!dir.join("x.tv.zip").exists());
    fs::remove_dir_all(dir).ok();
    Ok(())
}

#[test]
fn a_wrong_package_leaves_nothing() -> Result<()> {
    let base = serve(package()?)?;
    let dir = dir("wrong")?;
    let dest = dir.join("x.tv");
    let error = fetch_addon(&base, &release("0".repeat(64)), &dest, TIME).unwrap_err();
    assert_eq!(error.to_string(), "SHA-256 of x.tv.zip does not match");
    assert_eq!(fs::read_dir(&dir)?.count(), 0);
    let broken = b"not a zip".to_vec();
    let base = serve(broken.clone())?;
    assert!(fetch_addon(&base, &release(sha256(&broken)), &dest, TIME).is_err());
    assert_eq!(fs::read_dir(&dir)?.count(), 0);
    fs::remove_dir_all(dir).ok();
    Ok(())
}
