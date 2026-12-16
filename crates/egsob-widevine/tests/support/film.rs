// SPDX-License-Identifier: GPL-3.0-only
//! Small protected films for the stand-in module, and a server that has them.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

use super::support::mp4_box;

const WIDEVINE: [u8; 16] = [
    0xed, 0xef, 0x8b, 0xa9, 0x79, 0xd6, 0x4a, 0xce, 0xa3, 0xc8, 0x27, 0xdc, 0xd5, 0x1d, 0x21, 0xed,
];

/// The file with `frames`, each encrypted from its sixth byte on; also where its index
/// starts and ends.
fn file(frames: &[Vec<u8>]) -> (Vec<u8>, usize, usize) {
    let tenc = mp4_box(
        *b"tenc",
        &[&[0, 0, 0, 0, 0, 0, 1, 8][..], &[7; 16]].concat(),
    );
    let schm = mp4_box(*b"schm", b"\0\0\0\0cenc\0\0\0\0");
    let parts = [mp4_box(*b"frma", b"avc1"), schm, mp4_box(*b"schi", &tenc)].concat();
    let entry = [vec![0; 78], mp4_box(*b"sinf", &parts)].concat();
    let stsd = [vec![0; 8], mp4_box(*b"encv", &entry)].concat();
    let trak = [*b"stbl", *b"minf", *b"mdia", *b"trak"]
        .into_iter()
        .fold(mp4_box(*b"stsd", &stsd), |inner, kind| {
            mp4_box(kind, &inner)
        });
    let pssh = [&[0; 4][..], &WIDEVINE, &[0, 0, 0, 1, 9]].concat();
    let init = mp4_box(*b"moov", &[trak, mp4_box(*b"pssh", &pssh)].concat());
    let segment = segment(frames);
    let size = u32::try_from(segment.len()).unwrap_or(0).to_be_bytes();
    let index = [&[0; 23][..], &[1], &size, &[0; 8]].concat();
    let index = mp4_box(*b"sidx", &index);
    let (start, end) = (init.len(), init.len() + index.len());
    ([init, index, segment].concat(), start, end)
}

fn segment(frames: &[Vec<u8>]) -> Vec<u8> {
    let count = u32::try_from(frames.len()).unwrap_or(0).to_be_bytes();
    let sizes = || frames.iter().map(|f| u32::try_from(f.len()).unwrap_or(0));
    let mut senc = [&[0, 0, 0, 2][..], &count].concat();
    for size in sizes() {
        senc.extend([&[1; 8][..], &[0, 1, 0, 5], &(size - 5).to_be_bytes()].concat());
    }
    let moof = |start: usize| {
        let start = u32::try_from(start).unwrap_or(0).to_be_bytes();
        let mut trun = [&[0, 0, 2, 1][..], &count, &start].concat();
        trun.extend(sizes().flat_map(u32::to_be_bytes));
        let tfhd = mp4_box(*b"tfhd", &[0, 2, 0, 0, 0, 0, 0, 1]);
        let traf = [tfhd, mp4_box(*b"trun", &trun), mp4_box(*b"senc", &senc)].concat();
        mp4_box(*b"moof", &mp4_box(*b"traf", &traf))
    };
    let start = moof(0).len() + 8;
    [moof(start), mp4_box(*b"mdat", &frames.concat())].concat()
}

/// Serves the film with these video and audio frames at `/film.mpd`, the same as a live
/// stream of one segment, which starts at 7, at `/live.mpd`, and a licence server
/// that answers `yes` at `/yes`, `no` elsewhere; returns the server's URL.
pub fn serve(video: &[Vec<u8>], audio: &[Vec<u8>]) -> String {
    let (video, audio) = (file(video), file(audio));
    let set = |kind: &str, codec: &str, (_, start, end): &(Vec<u8>, usize, usize)| {
        format!(
            r#"<AdaptationSet contentType="{kind}"><Representation codecs="{codec}" height="720"
            bandwidth="1"><BaseURL>{kind}</BaseURL><SegmentBase indexRange="{start}-{}">
            <Initialization range="0-{}"/></SegmentBase></Representation></AdaptationSet>"#,
            end - 1,
            start - 1
        )
    };
    let sets = set("video", "avc1.640028", &video) + &set("audio", "mp4a.40.2", &audio);
    let manifest = format!("<MPD><Period>{sets}</Period></MPD>").into_bytes();
    let live = live_manifest().into_bytes();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap_or_else(|e| panic!("{e}"));
    let port = listener.local_addr().map_or(0, |address| address.port());
    thread::spawn(move || {
        for connection in listener.incoming().flatten() {
            let (path, range) = request(&connection);
            let content = match path.as_str() {
                "/film.mpd" => &manifest[..],
                "/video" => &video.0,
                "/audio" => &audio.0,
                "/live.mpd" => &live,
                "/live/video-init" => &video.0[..video.1],
                "/live/audio-init" => &audio.0[..audio.1],
                "/live/video-7" => &video.0[video.2..],
                "/live/audio-7" => &audio.0[audio.2..],
                "/yes" => b"yes",
                _ => b"no",
            };
            answer(&connection, content, range);
        }
    });
    format!("http://127.0.0.1:{port}")
}

fn live_manifest() -> String {
    let set = |kind: &str, codec: &str| {
        format!(
            r#"<AdaptationSet lang="fr"><SegmentTemplate timescale="1"
            initialization="$RepresentationID$-init" media="$RepresentationID$-$Time$">
            <SegmentTimeline><S t="7" d="2"/></SegmentTimeline></SegmentTemplate>
            <Representation id="{kind}" codecs="{codec}" height="720" bandwidth="1"/>
            </AdaptationSet>"#
        )
    };
    let sets = set("video", "avc1.64001F") + &set("audio", "mp4a.40.2");
    format!(r#"<MPD type="dynamic"><Period><BaseURL>live/</BaseURL>{sets}</Period></MPD>"#)
}

/// The request's path and the range it asks for; its body is read too.
fn request(connection: &TcpStream) -> (String, Option<(usize, usize)>) {
    let mut reader = BufReader::new(connection);
    let (mut path, mut range, mut body) = (String::new(), None, 0);
    loop {
        let mut line = String::new();
        reader.read_line(&mut line).ok();
        let line = line.trim().to_lowercase();
        if path.is_empty() {
            path.push_str(line.split(' ').nth(1).unwrap_or_default());
        } else if let Some(size) = line.strip_prefix("content-length: ") {
            body = size.parse().unwrap_or(0);
        } else if let Some(bytes) = line.strip_prefix("range: bytes=") {
            range = (bytes.split_once('-'))
                .and_then(|(from, to)| Some((from.parse().ok()?, to.parse().ok()?)));
        } else if line.is_empty() {
            break;
        }
    }
    reader.read_exact(&mut vec![0; body]).ok();
    (path, range)
}

fn answer(mut connection: &TcpStream, content: &[u8], range: Option<(usize, usize)>) {
    let (status, content) = match range {
        Some((from, to)) => ("206 Partial Content", &content[from..=to]),
        None => ("200 OK", content),
    };
    let size = content.len();
    let head = format!("HTTP/1.1 {status}\r\nContent-Length: {size}\r\nConnection: close\r\n\r\n");
    connection.write_all(head.as_bytes()).ok();
    connection.write_all(content).ok();
}
