// SPDX-License-Identifier: GPL-3.0-only
//! A local HTTP server for the tests: it answers each request with the status and body
//! `answer` gives for its method and path (`{server}` in it becomes the server's address),
//! and keeps the requests' heads.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::thread;

/// The heads of the requests received, as text.
pub type Heads = Arc<Mutex<Vec<String>>>;

/// Starts the server; returns its base URL and the requests' heads.
pub fn start(answer: fn(&str, &str) -> (u16, String)) -> (String, Heads) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap_or_else(|e| panic!("{e}"));
    let port = listener.local_addr().map_or(0, |address| address.port());
    let heads: Heads = Arc::default();
    let kept = Arc::clone(&heads);
    thread::spawn(move || {
        for mut connection in listener.incoming().flatten() {
            let mut reader = BufReader::new(&connection);
            let lines: Vec<String> = (reader.by_ref().lines().map_while(Result::ok))
                .take_while(|line| !line.is_empty())
                .collect();
            let length = (lines.iter())
                .find_map(|l| {
                    l.to_lowercase()
                        .strip_prefix("content-length:")
                        .map(str::to_owned)
                })
                .and_then(|n| n.trim().parse().ok())
                .unwrap_or(0);
            let mut body = vec![0; length];
            reader.read_exact(&mut body).ok();
            let first = lines.first().cloned().unwrap_or_default();
            let mut parts = first.split(' ');
            let (method, path) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""));
            let (status, text) = answer(method, path);
            let text = text.replace("{server}", &format!("127.0.0.1:{port}"));
            let head = format!("{}\n{}", lines.join("\n"), String::from_utf8_lossy(&body));
            kept.lock().unwrap_or_else(|e| panic!("{e}")).push(head);
            let reply = format!(
                "HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{text}",
                text.len()
            );
            connection.write_all(reply.as_bytes()).ok();
        }
    });
    (format!("http://127.0.0.1:{port}/api/v1"), heads)
}
