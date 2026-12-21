// SPDX-License-Identifier: GPL-3.0-only
//! The local address the player reads a torrent's file from (Chat Master D-421): HTTP on
//! 127.0.0.1, a free port, a path that cannot be guessed, and byte ranges, so the player can
//! seek. A range waits for its pieces; they are fetched first.

#[cfg(test)]
mod tests;

use std::fmt::Write as _;
use std::fs::File;
use std::io::{self, Read, SeekFrom};
use std::net::Ipv4Addr;
use std::sync::Arc;
use std::time::Duration;

use librqbit::ManagedTorrent;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncSeekExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::task::JoinHandle;

use crate::{Engine, Opened, TorrentError, TorrentRequest};

/// Longest wait for a request.
const REQUEST_TIME: Duration = Duration::from_secs(5);

/// A file of a torrent the player reads at [`TorrentStream::url`]; [`Engine::stop`] ends it.
pub struct TorrentStream {
    /// Where the player reads the file.
    pub url: String,
    opened: Opened,
    server: JoinHandle<()>,
}

/// What the torrent of a file that plays is doing (Chat Master D-436).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Activity {
    /// The peers connected.
    pub peers: u32,
    /// KiB a second downloaded and uploaded.
    pub down_kib: f64,
    pub up_kib: f64,
}

impl TorrentStream {
    /// The file's name in the torrent.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.opened.name
    }

    /// What its torrent is doing now; nothing before it is live.
    #[must_use]
    pub fn activity(&self) -> Activity {
        let Some(live) = self.opened.handle.stats().live else {
            return Activity::default();
        };
        Activity {
            peers: live.snapshot.peer_stats.live,
            down_kib: live.download_speed.mbps * 1024.0,
            up_kib: live.upload_speed.mbps * 1024.0,
        }
    }
}

impl Engine {
    /// Opens `request`'s file (see [`Engine::open`]) and serves it to the player.
    ///
    /// # Errors
    ///
    /// When the torrent cannot be opened, or no local port.
    pub fn play(&self, request: &TorrentRequest) -> Result<TorrentStream, TorrentError> {
        let opened = self.open(request)?;
        let bound = self
            .runtime()
            .block_on(TcpListener::bind((Ipv4Addr::LOCALHOST, 0)));
        let listener = bound.map_err(|error| TorrentError::Server(error.to_string()))?;
        let port =
            (listener.local_addr()).map_err(|error| TorrentError::Server(error.to_string()))?;
        let path = format!(
            "/{}",
            unguessable().map_err(|error| TorrentError::Server(error.to_string()))?
        );
        let file = Served {
            torrent: opened.handle.clone(),
            id: opened.file,
            length: opened.length,
        };
        let server = self.runtime().spawn(serve(listener, path.clone(), file));
        Ok(TorrentStream {
            url: format!("http://127.0.0.1:{}{path}", port.port()),
            opened,
            server,
        })
    }

    /// Ends `stream`: the address closes, and the torrent stops (see [`Engine::close`]).
    pub fn stop(&self, stream: TorrentStream) {
        stream.server.abort();
        self.close(stream.opened);
    }
}

/// The served file.
#[derive(Clone)]
struct Served {
    torrent: Arc<ManagedTorrent>,
    id: usize,
    length: u64,
}

/// Answers each connection to `listener` on its own task.
async fn serve(listener: TcpListener, path: String, file: Served) {
    while let Ok((connection, _)) = listener.accept().await {
        let (path, file) = (path.clone(), file.clone());
        tokio::spawn(async move {
            let _ = answer(connection, &path, file).await;
        });
    }
}

/// Answers one request: the file, or the range asked, for `GET` and `HEAD` on `path`.
async fn answer(mut connection: TcpStream, path: &str, file: Served) -> io::Result<()> {
    let head = tokio::time::timeout(REQUEST_TIME, read_head(&mut connection)).await??;
    let Some(request) = Request::parse(&head, path) else {
        return connection
            .write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n")
            .await;
    };
    let Some((start, end)) = request.range(file.length) else {
        let refused = format!(
            "HTTP/1.1 416 Range Not Satisfiable\r\nContent-Range: bytes */{}\r\nContent-Length: 0\r\n\r\n",
            file.length
        );
        return connection.write_all(refused.as_bytes()).await;
    };
    connection
        .write_all(request.answer(start, end, file.length).as_bytes())
        .await?;
    if request.head_only {
        return Ok(());
    }
    let mut stream = file
        .torrent
        .stream(file.id)
        .await
        .map_err(io::Error::other)?;
    stream.seek(SeekFrom::Start(start)).await?;
    tokio::io::copy(&mut stream.take(end - start + 1), &mut connection).await?;
    Ok(())
}

/// The request's lines up to the blank line, at most 16 KiB.
async fn read_head(connection: &mut TcpStream) -> io::Result<Vec<String>> {
    let mut reader = BufReader::new(connection.take(16 * 1024));
    let mut lines = Vec::new();
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).await? == 0 || line.trim_end().is_empty() {
            return Ok(lines);
        }
        lines.push(line.trim_end().to_owned());
    }
}

/// What a request asks.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Request {
    pub(crate) head_only: bool,
    /// `bytes=<from>-[<to>]`, if given.
    pub(crate) range: Option<(u64, Option<u64>)>,
}

impl Request {
    /// The request in `head` (its lines), if it is `GET` or `HEAD` of `path`.
    pub(crate) fn parse(head: &[String], path: &str) -> Option<Self> {
        let mut words = head.first()?.split_whitespace();
        let head_only = match words.next()? {
            "GET" => false,
            "HEAD" => true,
            _ => return None,
        };
        (words.next()? == path).then_some(())?;
        let range = (head.iter().skip(1))
            .filter_map(|line| line.split_once(':'))
            .find(|(name, _)| name.trim().eq_ignore_ascii_case("range"))
            .and_then(|(_, value)| value.trim().strip_prefix("bytes="))
            .and_then(|value| value.split_once('-'))
            .and_then(|(from, to)| Some((from.parse().ok()?, to.parse().ok())));
        Some(Self { head_only, range })
    }

    /// The first and last byte to send of a file of `length` bytes; `None` when the range
    /// starts past its end.
    pub(crate) fn range(&self, length: u64) -> Option<(u64, u64)> {
        let last = length.checked_sub(1)?;
        let (start, end) = self.range.unwrap_or((0, None));
        (start <= last).then(|| (start, end.unwrap_or(last).min(last)))
    }

    /// The status line and headers for bytes `start..=end` of `length`.
    pub(crate) fn answer(&self, start: u64, end: u64, length: u64) -> String {
        let status = if self.range.is_some() {
            "206 Partial Content"
        } else {
            "200 OK"
        };
        let range = if self.range.is_some() {
            format!("Content-Range: bytes {start}-{end}/{length}\r\n")
        } else {
            String::new()
        };
        format!(
            "HTTP/1.1 {status}\r\nContent-Type: application/octet-stream\r\nAccept-Ranges: bytes\r\n{range}Content-Length: {}\r\nConnection: close\r\n\r\n",
            end - start + 1
        )
    }
}

/// 16 random bytes in hexadecimal.
fn unguessable() -> io::Result<String> {
    let mut bytes = [0u8; 16];
    File::open("/dev/urandom")?.read_exact(&mut bytes)?;
    Ok(bytes.iter().fold(String::new(), |mut hex, byte| {
        let _ = write!(hex, "{byte:02x}");
        hex
    }))
}
