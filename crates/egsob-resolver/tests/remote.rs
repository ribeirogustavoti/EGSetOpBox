// SPDX-License-Identifier: GPL-3.0-only
//! Reading one file of an archive on a server, against a small server here.

use std::error::Error;
use std::io::{BufRead, BufReader, Cursor, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::Duration;

use egsob_resolver::fetch_entry;
use zip::write::SimpleFileOptions;

const TIME: Duration = Duration::from_secs(5);

/// A zip archive with a large file and a short text, behind something else, as in Google's
/// packages.
fn archive() -> Result<Vec<u8>, Box<dyn Error>> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let stored = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    zip.start_file("large", stored)?;
    zip.write_all(&vec![7; 1 << 20])?;
    zip.start_file("LICENSE", SimpleFileOptions::default())?;
    zip.write_all(b"You may not.\n")?;
    Ok([b"signature", &zip.finish()?.into_inner()[..]].concat())
}

/// Serves `file`, in parts when `parts`; returns its URL and how many bytes were sent.
fn serve(file: Vec<u8>, parts: bool) -> Result<(String, Arc<AtomicUsize>), Box<dyn Error>> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let url = format!("http://{}/package", listener.local_addr()?);
    let sent = Arc::new(AtomicUsize::new(0));
    let count = Arc::clone(&sent);
    thread::spawn(move || {
        for connection in listener.incoming().flatten() {
            let part = range(&connection).filter(|_| parts);
            let (status, body) = match part {
                Some((from, to)) => ("206 Partial Content", &file[from..=to]),
                None => ("200 OK", &file[..]),
            };
            count.fetch_add(body.len(), Ordering::Relaxed);
            let size = body.len();
            let head =
                format!("HTTP/1.1 {status}\r\nContent-Length: {size}\r\nConnection: close\r\n\r\n");
            (&connection)
                .write_all(&[head.as_bytes(), body].concat())
                .ok();
        }
    });
    Ok((url, sent))
}

/// The range that a request asks for.
fn range(connection: &TcpStream) -> Option<(usize, usize)> {
    let lines = BufReader::new(connection).lines().map_while(Result::ok);
    let head: Vec<String> = lines.take_while(|line| !line.is_empty()).collect();
    let bytes = (head.iter()).find_map(|line| line.split_once("bytes="))?.1;
    let (from, to) = bytes.split_once('-')?;
    Some((from.parse().ok()?, to.parse().ok()?))
}

#[test]
fn a_text_is_read_without_the_rest_of_the_archive() {
    let file = archive().unwrap();
    let size = file.len() as u64;
    let (url, sent) = serve(file, true).unwrap();
    let text = fetch_entry(&url, size, "LICENSE", TIME).unwrap();
    assert_eq!(text, "You may not.\n");
    assert!(sent.load(Ordering::Relaxed) < 64 * 1024);
    assert!(fetch_entry(&url, size, "other", TIME).is_err());
}

#[test]
fn a_server_that_sends_only_whole_files_is_an_error() {
    let file = archive().unwrap();
    let size = file.len() as u64;
    let (url, _) = serve(file, false).unwrap();
    assert!(fetch_entry(&url, size, "LICENSE", TIME).is_err());
}
