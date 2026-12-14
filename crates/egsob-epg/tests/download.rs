// SPDX-License-Identifier: GPL-3.0-only
//! The gzip-compressed guide, read and downloaded from a local HTTP server.

use std::io::{self, Read, Write};
use std::net::TcpListener;
use std::thread;
use std::time::Duration;

use flate2::Compression;
use flate2::write::GzEncoder;

use egsob_epg::{download_guide, read_guide_gz};

const GUIDE: &str = r#"<tv><programme start="20261214050000 +0000" stop="20261214060000 +0000" channel="a"><title>News</title></programme></tv>"#;

fn gzip(text: &str) -> io::Result<Vec<u8>> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(text.as_bytes())?;
    encoder.finish()
}

/// Serves `body` once on a local port, after a redirect from `/old`; the URL of `/old`.
fn serve(body: Vec<u8>) -> io::Result<String> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let address = listener.local_addr()?;
    thread::spawn(move || {
        for (index, connection) in listener.incoming().take(2).enumerate() {
            let Ok(mut stream) = connection else {
                return;
            };
            let mut request = [0; 1024];
            let _request_length = stream.read(&mut request);
            let response = if index == 0 {
                format!("HTTP/1.1 302 Found\r\nLocation: http://{address}/guide.xml.gz\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").into_bytes()
            } else {
                let mut response = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                )
                .into_bytes();
                response.extend_from_slice(&body);
                response
            };
            stream.write_all(&response).ok();
        }
    });
    Ok(format!("http://{address}/old"))
}

#[test]
fn reads_a_gzip_guide() {
    let programmes = read_guide_gz(gzip(GUIDE).unwrap().as_slice(), &["a"]).unwrap();
    assert_eq!(programmes.len(), 1);
    assert_eq!(programmes[0].title, "News");
    let error = read_guide_gz(GUIDE.as_bytes(), &["a"]).unwrap_err();
    assert!(error.to_string().starts_with("guide XML: "), "{error}");
}

#[test]
fn downloads_a_guide_after_a_redirect() {
    let url = serve(gzip(GUIDE).unwrap()).unwrap();
    let programmes = download_guide(&url, &["a"], Duration::from_secs(10)).unwrap();
    assert_eq!(programmes.len(), 1);
    let error = download_guide(
        "http://127.0.0.1:9/guide.xml.gz",
        &["a"],
        Duration::from_secs(10),
    )
    .unwrap_err();
    assert!(
        error.to_string().starts_with("HTTP http://127.0.0.1:9/"),
        "{error}"
    );
}
