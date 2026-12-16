// SPDX-License-Identifier: GPL-3.0-only
//! A small HTTP server on 127.0.0.1 that the player reads the clear streams from. A stream is
//! sent in chunks, so the player is told where it ends.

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
    connection.write_all(
        b"HTTP/1.1 200 OK\r\nContent-Type: video/mp4\r\nTransfer-Encoding: chunked\r\n\
          Connection: close\r\n\r\n",
    )?;
    write(&mut Chunks(connection))?;
    connection.write_all(b"0\r\n\r\n")?;
    Ok(())
}

/// Sends what is written to it as HTTP chunks.
struct Chunks<'a>(&'a TcpStream);

impl Write for Chunks<'_> {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        // An empty chunk would be the end of the stream.
        if !data.is_empty() {
            write!(self.0, "{:x}\r\n", data.len())?;
            self.0.write_all(data)?;
            self.0.write_all(b"\r\n")?;
        }
        Ok(data.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.0.flush()
    }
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
