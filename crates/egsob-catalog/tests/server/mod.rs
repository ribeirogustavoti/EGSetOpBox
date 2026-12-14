// SPDX-License-Identifier: GPL-3.0-only
//! A local HTTP server for the catalog tests: it answers each request with the next body and
//! passes on each request's first line.

use std::io::{self, BufRead, BufReader, Write};
use std::net::TcpListener;
use std::sync::mpsc::{self, Receiver};
use std::thread;

/// Serves `bodies` (JSON, `200 OK`) one per request on a local port; its base URL and the
/// request lines.
pub fn serve(bodies: Vec<String>) -> io::Result<(String, Receiver<String>)> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let address = listener.local_addr()?;
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        for body in bodies {
            let Ok((mut stream, _)) = listener.accept() else {
                return;
            };
            let mut line = String::new();
            let mut reader = BufReader::new(&stream);
            if reader.read_line(&mut line).is_err() {
                return;
            }
            sender.send(line.trim_end().to_owned()).ok();
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            stream.write_all(response.as_bytes()).ok();
        }
    });
    Ok((format!("http://{address}"), receiver))
}
