// SPDX-License-Identifier: GPL-3.0-only
//! A torrent's file read through the local address, from a seeder on this machine, with a
//! memory limit far below the file's size: the start, read again at the end, has been
//! dropped and is downloaded again.

use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::path::Path;
use std::sync::Arc;

use egsob_torrent::{Engine, EngineConfig, TorrentRequest};
use librqbit::spawn_utils::BlockingSpawner;
use librqbit::{
    AddTorrent, AddTorrentOptions, CreateTorrentOptions, ListenerMode, ListenerOptions, Session,
    SessionOptions, create_torrent,
};

const PIECE: u32 = 256 * 1024;
const LENGTH: usize = 12 * 1024 * 1024;

/// A seeder of a file of `LENGTH` bytes in `dir`: its session, its address, the info hash and
/// the bytes.
fn seeder(
    runtime: &tokio::runtime::Runtime,
    dir: &Path,
) -> anyhow::Result<(Arc<Session>, SocketAddr, String, Vec<u8>)> {
    let data: Vec<u8> = (0..LENGTH)
        .map(|i| u8::try_from(i * 7 % 251).unwrap_or(0))
        .collect();
    let file = dir.join("film.mp4");
    std::fs::write(&file, &data)?;
    runtime.block_on(async {
        let options = CreateTorrentOptions {
            piece_length: Some(PIECE),
            ..Default::default()
        };
        let torrent = create_torrent(&file, options, &BlockingSpawner::new(2)).await?;
        let listen = ListenerOptions {
            mode: ListenerMode::TcpOnly,
            listen_addr: SocketAddr::from((Ipv4Addr::LOCALHOST, 0)),
            ..Default::default()
        };
        let options = SessionOptions {
            dht: None,
            persistence: None,
            fastresume: false,
            listen: Some(listen),
            ..Default::default()
        };
        let session = Session::new_with_opts(dir.to_owned(), options).await?;
        let added = session
            .add_torrent(
                AddTorrent::TorrentFileBytes(torrent.as_bytes()?),
                Some(AddTorrentOptions {
                    overwrite: true,
                    ..Default::default()
                }),
            )
            .await?;
        let handle = added
            .into_handle()
            .ok_or_else(|| anyhow::anyhow!("not added"))?;
        handle.wait_until_completed().await?;
        let addr = session
            .listen_addr()
            .ok_or_else(|| anyhow::anyhow!("no address"))?;
        Ok((session, addr, torrent.meta.info_hash.as_string(), data))
    })
}

/// Bytes `from..=to` of `url`.
fn get(url: &str, from: usize, to: usize) -> std::io::Result<Vec<u8>> {
    let rest = url.strip_prefix("http://").unwrap_or(url);
    let (host, path) = rest.split_at(rest.find('/').unwrap_or(rest.len()));
    let mut connection = TcpStream::connect(host)?;
    let request =
        format!("GET {path} HTTP/1.1\r\nHost: {host}\r\nRange: bytes={from}-{to}\r\n\r\n");
    connection.write_all(request.as_bytes())?;
    let mut answer = Vec::new();
    connection.read_to_end(&mut answer)?;
    let body = answer
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .unwrap_or(0)
        + 4;
    assert!(answer.starts_with(b"HTTP/1.1 206"));
    Ok(answer.split_off(body))
}

#[test]
fn the_file_plays_and_a_dropped_start_is_downloaded_again() {
    let dir = std::env::temp_dir().join(format!("egsob-torrent-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let (_seeding, seeder, info_hash, data) = seeder(&runtime, &dir).unwrap();

    let config = EngineConfig {
        cache_bytes: 1024 * 1024,
        upload_bytes_per_second: 0,
    };
    let engine = Engine::start(&dir, config).unwrap();
    let request = TorrentRequest {
        info_hash,
        file_index: None,
        trackers: Vec::new(),
        peers: vec![seeder],
    };
    let stream = engine.play(&request).unwrap();
    assert_eq!(stream.name(), "film.mp4");

    assert_eq!(get(&stream.url, 0, LENGTH - 1).unwrap(), data);
    assert_eq!(get(&stream.url, 0, 999_999).unwrap(), data[..1_000_000]);
    assert_eq!(
        get(&stream.url, 5_000_000, 5_999_999).unwrap(),
        data[5_000_000..6_000_000]
    );

    engine.stop(stream);
    let _ = std::fs::remove_dir_all(&dir);
}
