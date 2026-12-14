// SPDX-License-Identifier: GPL-3.0-only
//! TMDB's popular lists from a local HTTP server (Chat Master D-328).

use std::io::{self, BufRead, BufReader, Write};
use std::net::TcpListener;
use std::sync::mpsc::{self, Receiver};
use std::thread;

use egsob_catalog::{Kind, Tmdb};

const MOVIES: &str = r#"{"page":1,"total_pages":500,"results":[
 {"id":27205,"title":"Inception","release_date":"2010-07-15","poster_path":"/p.jpg","backdrop_path":"/b.jpg","overview":"Dreams."},
 {"id":1,"title":"No date","release_date":"","poster_path":null,"backdrop_path":null}]}"#;

const SERIES: &str = r#"{"page":2,"total_pages":3,"results":[
 {"id":1399,"name":"Game of Thrones","first_air_date":"2011-04-17","poster_path":"/g.jpg","overview":"Winter."}]}"#;

/// Serves `bodies` (JSON, `200 OK`) one per request on a local port; its base URL and the
/// request lines.
fn serve(bodies: Vec<String>) -> io::Result<(String, Receiver<String>)> {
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

#[test]
fn popular_movies_are_read_with_the_key_and_the_language() {
    let (base, requests) = serve(vec![MOVIES.to_owned()]).unwrap();
    let page = Tmdb::with_base(&base, "secret-key")
        .popular(Kind::Movie, 1)
        .unwrap();
    assert_eq!(
        (page.page, page.total_pages, page.titles.len()),
        (1, 500, 2)
    );
    let inception = &page.titles[0];
    assert_eq!((inception.kind, inception.id), (Kind::Movie, 27205));
    assert_eq!(
        (inception.name.as_str(), inception.year),
        ("Inception", Some(2010))
    );
    assert_eq!(
        inception.poster_url.as_deref(),
        Some("https://image.tmdb.org/t/p/w342/p.jpg")
    );
    assert_eq!(
        inception.backdrop_url.as_deref(),
        Some("https://image.tmdb.org/t/p/w780/b.jpg")
    );
    assert_eq!(inception.overview, "Dreams.");
    assert_eq!(
        (page.titles[1].year, page.titles[1].poster_url.as_deref()),
        (None, None)
    );
    let request = requests.recv().unwrap();
    assert!(request.starts_with("GET /movie/popular?"), "{request}");
    for part in ["api_key=secret-key", "language=en-US", "page=1"] {
        assert!(request.contains(part), "{request}");
    }
}

#[test]
fn popular_series_use_the_tv_path_and_names() {
    let (base, requests) = serve(vec![SERIES.to_owned()]).unwrap();
    let page = Tmdb::with_base(&base, "k")
        .popular(Kind::Series, 2)
        .unwrap();
    assert_eq!(page.titles[0].name, "Game of Thrones");
    assert_eq!(
        (page.titles[0].kind, page.titles[0].year),
        (Kind::Series, Some(2011))
    );
    assert!(requests.recv().unwrap().starts_with("GET /tv/popular?"));
}

#[test]
fn images_can_come_from_another_host() {
    let (base, _requests) = serve(vec![SERIES.to_owned()]).unwrap();
    let page = Tmdb::with_base(&base, "k")
        .with_images("http://images.test/t/p/")
        .popular(Kind::Series, 2)
        .unwrap();
    assert_eq!(
        page.titles[0].poster_url.as_deref(),
        Some("http://images.test/t/p/w342/g.jpg")
    );
}

#[test]
fn failures_name_what_was_asked_and_never_the_key() {
    let (base, _requests) = serve(vec!["not json".to_owned()]).unwrap();
    let error = Tmdb::with_base(&base, "secret-key")
        .popular(Kind::Movie, 1)
        .unwrap_err();
    assert!(
        error
            .to_string()
            .starts_with("movie/popular: unexpected answer: "),
        "{error}"
    );
    let error = Tmdb::with_base("http://127.0.0.1:9", "secret-key")
        .popular(Kind::Movie, 1)
        .unwrap_err();
    assert!(error.to_string().starts_with("movie/popular: "), "{error}");
    assert!(!error.to_string().contains("secret-key"), "{error}");
}
