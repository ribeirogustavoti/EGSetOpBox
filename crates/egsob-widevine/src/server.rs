// SPDX-License-Identifier: GPL-3.0-only
//! A small HTTP server on 127.0.0.1 that the player reads the clear streams from.

use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use crate::WidevineError;

/// Longest wait for a request.
const REQUEST_TIME: Duration = Duration::from_secs(5);

/// The longest request read.
const MAX_REQUEST: u64 = 16 * 1024;

/// Starts the server on a free port, which it returns. For `GET <path>`, `find(path)` gives
/// what writes the answer's content, or `None` when there is nothing there.
///
/// # Errors
///
/// When no port can be opened.
pub fn start<F, W>(find: F) -> io::Result<u16>
where
    F: Fn(&str) -> Option<W> + Send + Sync + 'static,
    W: FnOnce(&mut dyn Write) -> Result<(), WidevineError>,
{
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    let port = listener.local_addr()?.port();
    let find = Arc::new(find);
    thread::spawn(move || {
        for connection in listener.incoming().flatten() {
            let find = Arc::clone(&find);
            thread::spawn(move || match answer(&connection, &*find) {
                // The player closes the connection when it stops.
                Ok(()) | Err(WidevineError::Io(_)) => {}
                Err(error) => tracing::warn!("Widevine stream: {error}"),
            });
        }
    });
    Ok(port)
}

/// Reads one request and writes its answer.
fn answer<F, W>(mut connection: &TcpStream, find: &F) -> Result<(), WidevineError>
where
    F: Fn(&str) -> Option<W>,
    W: FnOnce(&mut dyn Write) -> Result<(), WidevineError>,
{
    connection.set_read_timeout(Some(REQUEST_TIME))?;
    let path = read_request(connection)?;
    let Some(write) = path.as_deref().and_then(find) else {
        connection.write_all(b"HTTP/1.1 404 Not Found\r\nConnection: close\r\n\r\n")?;
        return Ok(());
    };
    connection
        .write_all(b"HTTP/1.1 200 OK\r\nContent-Type: video/mp4\r\nConnection: close\r\n\r\n")?;
    write(&mut connection)
}

/// The path of a `GET` request, read to its end; `None` for any other request.
fn read_request(connection: &TcpStream) -> io::Result<Option<String>> {
    let mut lines = BufReader::new(connection.take(MAX_REQUEST)).lines();
    let first = lines.next().transpose()?.unwrap_or_default();
    for line in lines {
        if line?.is_empty() {
            break;
        }
    }
    let mut words = first.split(' ');
    let get = words.next() == Some("GET");
    Ok(words.next().filter(|_| get).map(str::to_owned))
}
