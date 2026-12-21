// SPDX-License-Identifier: GPL-3.0-only

use super::Request;

fn head(lines: &[&str]) -> Vec<String> {
    lines.iter().map(|line| (*line).to_owned()).collect()
}

#[test]
fn a_get_of_the_path_with_a_range_is_read() {
    let request = Request::parse(&head(&["GET /abc HTTP/1.1", "Range: bytes=100-"]), "/abc");
    assert_eq!(
        request,
        Some(Request {
            head_only: false,
            range: Some((100, None))
        })
    );
}

#[test]
fn head_and_a_closed_range_are_read() {
    let request = Request::parse(&head(&["HEAD /abc HTTP/1.1", "range:bytes=5-9"]), "/abc");
    assert_eq!(
        request,
        Some(Request {
            head_only: true,
            range: Some((5, Some(9)))
        })
    );
}

#[test]
fn another_path_or_method_is_refused() {
    assert_eq!(
        Request::parse(&head(&["GET /other HTTP/1.1"]), "/abc"),
        None
    );
    assert_eq!(Request::parse(&head(&["POST /abc HTTP/1.1"]), "/abc"), None);
    assert_eq!(Request::parse(&[], "/abc"), None);
}

#[test]
fn a_range_ends_at_the_file_end() {
    let open = Request {
        head_only: false,
        range: Some((10, None)),
    };
    assert_eq!(open.range(100), Some((10, 99)));
    let long = Request {
        head_only: false,
        range: Some((10, Some(500))),
    };
    assert_eq!(long.range(100), Some((10, 99)));
    let whole = Request {
        head_only: false,
        range: None,
    };
    assert_eq!(whole.range(100), Some((0, 99)));
}

#[test]
fn a_range_past_the_end_is_refused() {
    let past = Request {
        head_only: false,
        range: Some((100, None)),
    };
    assert_eq!(past.range(100), None);
    assert_eq!(past.range(0), None);
}

#[test]
fn a_range_is_answered_with_206_and_its_bytes() {
    let request = Request {
        head_only: false,
        range: Some((10, None)),
    };
    let answer = request.answer(10, 99, 100);
    assert!(answer.starts_with("HTTP/1.1 206 Partial Content\r\n"));
    assert!(answer.contains("Content-Range: bytes 10-99/100\r\n"));
    assert!(answer.contains("Content-Length: 90\r\n"));
    assert!(answer.ends_with("\r\n\r\n"));
}

#[test]
fn the_whole_file_is_answered_with_200() {
    let answer = Request {
        head_only: false,
        range: None,
    }
    .answer(0, 99, 100);
    assert!(answer.starts_with("HTTP/1.1 200 OK\r\n"));
    assert!(!answer.contains("Content-Range"));
    assert!(answer.contains("Content-Length: 100\r\n"));
}
