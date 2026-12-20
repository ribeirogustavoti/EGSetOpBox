// SPDX-License-Identifier: GPL-3.0-only
//! Downloads and licence requests, against a small server here.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::thread;

use egsob_widevine::fetch::Fetcher;

/// Answers one connection per item of `answers`, in order; returns the server's address.
fn serve(answers: Vec<&'static str>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap_or_else(|e| panic!("{e}"));
    let address = listener.local_addr().map(|a| a.to_string());
    thread::spawn(move || {
        for (answer, connection) in answers.into_iter().zip(listener.incoming().flatten()) {
            let mut reader = BufReader::new(&connection);
            let mut body = 0;
            loop {
                let mut line = String::new();
                reader.read_line(&mut line).ok();
                if let Some(size) = line.to_lowercase().strip_prefix("content-length:") {
                    body = size.trim().parse().unwrap_or(0);
                }
                if line.trim().is_empty() {
                    break;
                }
            }
            reader.read_exact(&mut vec![0; body]).ok();
            (&connection).write_all(answer.as_bytes()).ok();
        }
    });
    address.unwrap_or_default()
}

const PART: &str =
    "HTTP/1.1 206 Partial Content\r\nContent-Length: 3\r\nConnection: close\r\n\r\nabc";
const WHOLE: &str = "HTTP/1.1 200 OK\r\nContent-Length: 3\r\nConnection: close\r\n\r\nabc";
const BROKEN: &str = "HTTP/1.1 503 Busy\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";

#[test]
fn a_part_of_a_file_is_tried_again() {
    let address = serve(vec![BROKEN, PART]);
    let bytes = Fetcher::default().range(&format!("http://{address}/v.mp4"), (5, 7));
    assert_eq!(bytes.unwrap(), b"abc");
}

#[test]
fn a_part_of_another_size_is_an_error() {
    let address = serve(vec![PART; 3]);
    let error = Fetcher::default()
        .range(&format!("http://{address}/v.mp4"), (5, 8))
        .unwrap_err();
    assert_eq!(
        error.to_string(),
        "127.0.0.1 did not answer as expected (a part of a file is incomplete)"
    );
}

#[test]
fn a_server_that_sends_the_whole_file_is_an_error() {
    let address = serve(vec![WHOLE; 3]);
    let error = Fetcher::default()
        .range(&format!("http://{address}/v.mp4"), (5, 7))
        .unwrap_err();
    assert!(error.to_string().contains("does not send parts"));
}

#[test]
fn texts_and_licence_answers_are_read() {
    let address = serve(vec![WHOLE, WHOLE]);
    let fetcher = Fetcher::default();
    assert_eq!(
        fetcher.text(&format!("http://{address}/m.mpd")).unwrap(),
        "abc"
    );
    let answer = fetcher.post(&format!("http://{address}/licence"), b"question");
    assert_eq!(answer.unwrap(), b"abc");
}

#[test]
fn an_error_names_the_host_and_not_the_rest_of_the_url() {
    let address = serve(vec![BROKEN]);
    let error = Fetcher::default()
        .text(&format!("http://{address}/m.mpd?token=secret"))
        .unwrap_err();
    assert_eq!(
        error.to_string(),
        "127.0.0.1 did not answer as expected (http status: 503)"
    );
    let error = Fetcher::default().text("secret url").unwrap_err();
    assert!(!error.to_string().contains("secret"));
}
