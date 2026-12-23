// SPDX-License-Identifier: GPL-3.0-only
//! The local HTTP server the tests ask instead of `OpenSubtitles`.

mod server;

use std::io::{Read, Write};
use std::net::TcpStream;

fn answer(method: &str, path: &str) -> (u16, String) {
    match (method, path) {
        ("POST", "/api/v1/echo") => (200, "at {server}".into()),
        _ => (404, "{}".into()),
    }
}

/// Sends `request` to the server at `base`; the whole reply.
fn ask(base: &str, request: &str) -> String {
    let host = (base.trim_start_matches("http://").split('/').next()).unwrap_or_default();
    let mut stream = TcpStream::connect(host).unwrap_or_else(|e| panic!("{e}"));
    stream
        .write_all(request.as_bytes())
        .unwrap_or_else(|e| panic!("{e}"));
    let mut reply = String::new();
    stream
        .read_to_string(&mut reply)
        .unwrap_or_else(|e| panic!("{e}"));
    reply
}

#[test]
fn it_answers_keeps_the_head_and_names_itself() {
    let (base, heads) = server::start(answer);
    let host = base
        .trim_start_matches("http://")
        .split('/')
        .next()
        .unwrap_or_default();
    let post = "POST /api/v1/echo HTTP/1.1\r\nHost: x\r\nContent-Length: 2\r\n\r\nhi";
    let reply = ask(&base, post);
    assert!(reply.starts_with("HTTP/1.1 200"), "{reply}");
    assert!(reply.ends_with(&format!("at {host}")), "{reply}");
    let reply = ask(&base, "GET /other HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(reply.starts_with("HTTP/1.1 404"), "{reply}");
    let heads = heads.lock().unwrap_or_else(|e| panic!("{e}"));
    assert!(heads[0].starts_with("POST /api/v1/echo") && heads[0].ends_with("hi"));
}
