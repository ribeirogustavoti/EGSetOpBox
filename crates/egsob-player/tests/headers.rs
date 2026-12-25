// SPDX-License-Identifier: GPL-3.0-only
//! A stream's own User-Agent and Referer (Chat Master D-465): the `loadfile` options text,
//! and a headless load with them against real libmpv.

mod common;

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::Duration;

use egsob_player::{StreamHeaders, file_options};

const USER_AGENT: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko)";
const REFERER: &str = "https://www.rtp.pt/";

#[test]
fn both_headers_are_written_with_their_byte_lengths() {
    let headers = StreamHeaders {
        user_agent: Some(USER_AGENT.to_owned()),
        referer: Some(REFERER.to_owned()),
    };
    let expected = format!("user-agent=%70%{USER_AGENT},referrer=%19%{REFERER}");
    assert_eq!(file_options(&headers), expected);
}

#[test]
fn one_header_alone_has_no_separator() {
    let headers = StreamHeaders {
        user_agent: None,
        referer: Some(REFERER.to_owned()),
    };
    assert_eq!(file_options(&headers), format!("referrer=%19%{REFERER}"));
}

#[test]
fn no_headers_write_no_options() {
    assert_eq!(file_options(&StreamHeaders::default()), "");
}

#[test]
fn a_stream_with_headers_plays_with_its_audio() {
    let player = common::headless();
    let headers = StreamHeaders {
        user_agent: Some(USER_AGENT.to_owned()),
        referer: Some(REFERER.to_owned()),
    };
    player
        .load_with_headers(common::TEST_VIDEO, Some(common::TEST_AUDIO), &headers)
        .unwrap();
    let _duration = common::wait_for(|| player.duration());
    player
        .load_with_headers(common::TEST_VIDEO, None, &StreamHeaders::default())
        .unwrap();
    let _duration = common::wait_for(|| player.duration());
}

/// Serves `404` on a local port and sends the `User-Agent` and `Referer` of each request.
fn header_server() -> (String, Receiver<(String, String)>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap_or_else(|e| panic!("{e}"));
    let address = format!(
        "http://{}/stream.ts",
        listener.local_addr().unwrap_or_else(|e| panic!("{e}"))
    );
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap_or_else(|e| panic!("{e}"));
            let (mut agent, mut referer) = (String::new(), String::new());
            for line in BufReader::new(&stream).lines() {
                let line = line.unwrap_or_else(|e| panic!("{e}"));
                if line.is_empty() {
                    break;
                }
                let lower = line.to_ascii_lowercase();
                if lower.starts_with("user-agent:") {
                    line[11..].trim().clone_into(&mut agent);
                } else if lower.starts_with("referer:") {
                    line[8..].trim().clone_into(&mut referer);
                }
            }
            let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n");
            if sender.send((agent, referer)).is_err() {
                return;
            }
        }
    });
    (address, receiver)
}

#[test]
fn the_headers_go_with_their_stream_only() {
    let (address, requests) = header_server();
    let player = common::headless();
    let headers = StreamHeaders {
        user_agent: Some(USER_AGENT.to_owned()),
        referer: Some(REFERER.to_owned()),
    };
    player.load_with_headers(&address, None, &headers).unwrap();
    let wait = Duration::from_secs(10);
    let first = requests.recv_timeout(wait).unwrap();
    assert_eq!(first, (USER_AGENT.to_owned(), REFERER.to_owned()));
    while requests.recv_timeout(Duration::from_millis(500)).is_ok() {}
    player.load(&address).unwrap();
    let (agent, referer) = requests.recv_timeout(wait).unwrap();
    assert!(agent.starts_with("libmpv"), "{agent}");
    assert_eq!(referer, "");
}
