// SPDX-License-Identifier: GPL-3.0-only
//! The local server that the player reads from.

use std::io::{Read, Write};
use std::net::TcpStream;

use egsob_widevine::WidevineError;
use egsob_widevine::server::start;

/// Sends `request` to the server at `port` and reads the whole answer.
fn ask(port: u16, request: &str) -> String {
    let mut answer = String::new();
    if let Ok(mut connection) = TcpStream::connect(("127.0.0.1", port)) {
        connection.write_all(request.as_bytes()).ok();
        connection.read_to_string(&mut answer).ok();
    }
    answer
}

/// A server with the text `film` at `/a/video`, and a stream that breaks at `/a/audio`.
fn server() -> u16 {
    start(|path: &str| {
        let video = match path {
            "/a/video" => true,
            "/a/audio" => false,
            _ => return None,
        };
        Some(move |out: &mut dyn Write| {
            out.write_all(b"film")?;
            if video {
                return Ok(());
            }
            Err(WidevineError::Mp4("broken".to_owned()))
        })
    })
    .unwrap_or(0)
}

#[test]
fn a_stream_is_sent() {
    let answer = ask(
        server(),
        "GET /a/video HTTP/1.1\r\nHost: x\r\nRange: bytes=0-\r\n\r\n",
    );
    assert!(answer.starts_with("HTTP/1.1 200 OK\r\n"));
    assert!(answer.ends_with("\r\n\r\n4\r\nfilm\r\n0\r\n\r\n"));
}

#[test]
fn other_paths_and_requests_are_not_found() {
    let port = server();
    for request in [
        "GET /b/video HTTP/1.1\r\n\r\n",
        "POST /a/video HTTP/1.1\r\n\r\n",
        "nonsense\r\n\r\n",
    ] {
        assert!(ask(port, request).starts_with("HTTP/1.1 404 "));
    }
}

#[test]
fn a_stream_that_breaks_has_no_end_and_the_server_goes_on() {
    let port = server();
    assert!(ask(port, "GET /a/audio HTTP/1.1\r\n\r\n").ends_with("4\r\nfilm\r\n"));
    assert!(ask(port, "GET /a/video HTTP/1.1\r\n\r\n").ends_with("0\r\n\r\n"));
}
