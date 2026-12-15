// SPDX-License-Identifier: GPL-3.0-only
//! Test only (Chat Master D-352 step 2): plays a Widevine DASH demo through Google's module.
//! wvtest <cdm.so> <licence url> <port> <video.mp4 url> <audio.mp4 url>
//! Serves clear fMP4 on 127.0.0.1:<port>/0 (video) and /1 (audio); nothing is written to disk.
mod mp4;
use std::ffi::CString;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::Arc;
use std::time::{Duration, Instant};
unsafe extern "C" {
    fn wv_open(path: *const i8_, ver: *mut i8_, cap: u32) -> i32;
    fn wv_session(promise: u32, pssh: *const u8, n: u32);
    fn wv_update(promise: u32, s: *const u8, sn: u32, r: *const u8, rn: u32);
    fn wv_tick();
    fn wv_event(a: *mut i32, s: *mut u8, sn: *mut u32, d: *mut u8, dn: *mut u32) -> i32;
    fn wv_decrypt(
        data: *mut u8,
        n: u32,
        kid: *const u8,
        iv: *const u8,
        sub: *const u32,
        subs: u32,
        cbcs: i32,
        crypt: u32,
        skip: u32,
        ts: i64,
    ) -> i32;
    fn wv_close();
}
#[allow(non_camel_case_types)]
type i8_ = std::ffi::c_char;
type Res<T> = Result<T, Box<dyn std::error::Error + Send + Sync>>;
fn get(agent: &ureq::Agent, url: &str, from: u64, to: u64) -> Res<Vec<u8>> {
    let mut v = vec![];
    agent
        .get(url)
        .set("Range", &format!("bytes={from}-{to}"))
        .call()?
        .into_reader()
        .read_to_end(&mut v)?;
    Ok(v)
}
fn event() -> Option<(i32, i32, Vec<u8>, Vec<u8>)> {
    let (mut a, mut s, mut sn, mut d, mut dn) =
        (0, vec![0u8; 256], 256u32, vec![0u8; 65536], 65536u32);
    let k = unsafe { wv_event(&mut a, s.as_mut_ptr(), &mut sn, d.as_mut_ptr(), &mut dn) };
    if k == 0 {
        return None;
    }
    s.truncate(sn as usize);
    d.truncate(dn as usize);
    Some((k, a, s, d))
}
/// Handles what the module asks: licence messages go to the licence server. Returns usable keys seen.
fn pump(agent: &ureq::Agent, licence: &str, start: Instant) -> Res<usize> {
    unsafe { wv_tick() };
    let mut usable = 0;
    while let Some((kind, a, s, d)) = event() {
        let t = start.elapsed().as_secs_f64();
        match kind {
            1 => println!("[{t:.2}] module initialised: {}", a == 1),
            4 => println!(
                "[{t:.2}] REJECTED promise {a}: {} (code {})",
                String::from_utf8_lossy(&d),
                String::from_utf8_lossy(&s)
            ),
            5 => {
                let mut r = vec![];
                agent
                    .post(licence)
                    .set("Content-Type", "application/octet-stream")
                    .send_bytes(&d)?
                    .into_reader()
                    .read_to_end(&mut r)?;
                println!(
                    "[{t:.2}] message type {a}, {} bytes -> answer {} bytes",
                    d.len(),
                    r.len()
                );
                unsafe { wv_update(100, s.as_ptr(), s.len() as u32, r.as_ptr(), r.len() as u32) };
            }
            6 => {
                let st = String::from_utf8_lossy(&d).into_owned();
                println!("[{t:.2}] keys {a}, statuses {st} (0 = usable)");
                usable += st.matches('0').count();
            }
            7 => println!("[{t:.2}] licence expiry {}", String::from_utf8_lossy(&d)),
            8 => println!("[{t:.2}] session closed"),
            9 => println!("[{t:.2}] note: {} ({a})", String::from_utf8_lossy(&d)),
            _ => {}
        }
    }
    Ok(usable)
}
struct Track {
    url: String,
    init: Vec<u8>,
    p: mp4::Protection,
    segments: Vec<(u64, u64)>,
}
fn track(agent: &ureq::Agent, url: &str) -> Res<Track> {
    let mut head = get(agent, url, 0, 65535)?;
    let (mut init, mut segments) = (0, vec![]);
    for (t, s, c, e) in mp4::boxes(&head, 0, head.len()) {
        match &t {
            b"sidx" => segments = mp4::sidx(&head, c, e),
            b"moof" => break,
            b"moov" => init = e,
            b"ftyp" => init = init.max(e),
            _ => {
                let _ = s;
            }
        }
    }
    head.truncate(init);
    let p = mp4::clear_init(&mut head);
    println!(
        "{}: {} segments, scheme {}, iv {}, pssh {}",
        url.rsplit('/').next().unwrap_or(url),
        segments.len(),
        p.scheme,
        p.iv_size,
        p.pssh.len()
    );
    Ok(Track {
        url: url.into(),
        init: head,
        p,
        segments,
    })
}
fn serve(
    agent: &ureq::Agent,
    t: &Track,
    mut out: impl Write,
    name: &str,
    skip: usize,
    start: Instant,
) -> Res<()> {
    write!(
        out,
        "HTTP/1.1 200 OK\r\nContent-Type: video/mp4\r\nConnection: close\r\n\r\n"
    )?;
    out.write_all(&t.init)?;
    let mut refused = 0u32;
    let (mut n, mut bytes, mut busy, mut worst) = (0u32, 0u64, Duration::ZERO, Duration::ZERO);
    for (i, (from, to)) in t.segments.iter().enumerate().skip(skip) {
        let mut b = get(agent, &t.url, *from, *to)?;
        for (k, s) in mp4::samples(&mut b, &t.p)?.into_iter().enumerate() {
            let d = &mut b[s.at..s.at + s.size];
            let a = Instant::now();
            let st = unsafe {
                wv_decrypt(
                    d.as_mut_ptr(),
                    d.len() as u32,
                    t.p.kid.as_ptr(),
                    s.iv.as_ptr(),
                    s.sub.as_ptr(),
                    (s.sub.len() / 2) as u32,
                    i32::from(t.p.scheme == "cbcs"),
                    t.p.crypt,
                    t.p.skip,
                    0,
                )
            };
            let a = a.elapsed();
            busy += a;
            worst = worst.max(a);
            n += 1;
            bytes += s.size as u64;
            if a > Duration::from_millis(50) {
                println!(
                    "[{:.2}] {name}: slow decrypt {:.0} ms, segment {i} sample {k}",
                    start.elapsed().as_secs_f64(),
                    a.as_secs_f64() * 1e3
                );
            }
            if st == 2 && name == "video" && d.len() > 5 {
                // The module refused this frame: leave it out (an H.264 filler unit of the same size).
                refused += 1;
                let n = (d.len() - 4) as u32;
                d[..4].copy_from_slice(&n.to_be_bytes());
                d[4] = 12;
                d[5..].fill(0xff);
                let last = d.len() - 1;
                d[last] = 0x80;
            } else if st != 0 {
                return Err(format!("decrypt status {st} in segment {i} sample {k}").into());
            }
        }
        if i % 10 == 9 {
            println!(
                "{name}: segment {i}, {n} samples, {:.1} MB, decrypt {:.3} ms/sample, worst {:.2} ms",
                bytes as f64 / 1e6,
                busy.as_secs_f64() * 1e3 / f64::from(n.max(1)),
                worst.as_secs_f64() * 1e3
            );
        }
        out.write_all(&b)?;
    }
    println!(
        "{name}: END {n} samples, {refused} refused, decrypt total {:.2} s",
        busy.as_secs_f64()
    );
    Ok(())
}
fn main() -> Res<()> {
    let a: Vec<String> = std::env::args().collect();
    let start = Instant::now();
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .build();
    let mut ver = vec![0u8; 256];
    let rc = unsafe {
        wv_open(
            CString::new(a[1].as_str())?.as_ptr(),
            ver.as_mut_ptr().cast(),
            256,
        )
    };
    println!(
        "module {} (open result {rc})",
        String::from_utf8_lossy(&ver).trim_end_matches('\0')
    );
    if rc != 0 {
        return Err("the module did not open".into());
    }
    let tracks = Arc::new([track(&agent, &a[4])?, track(&agent, &a[5])?]);
    for (i, t) in tracks.iter().enumerate() {
        let pssh = t.p.pssh.first().ok_or("no Widevine pssh in the file")?;
        unsafe { wv_session(i as u32 + 1, pssh.as_ptr(), pssh.len() as u32) };
    }
    let mut usable = 0;
    while usable < 2 && start.elapsed() < Duration::from_secs(20) {
        usable += pump(&agent, &a[2], start)?;
        std::thread::sleep(Duration::from_millis(5));
    }
    if usable < 2 {
        return Err("no usable keys after 20 s".into());
    }
    let (pa, lic) = (agent.clone(), a[2].clone());
    std::thread::spawn(move || {
        loop {
            if let Err(e) = pump(&pa, &lic, start) {
                println!("pump: {e}");
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    });
    let l = TcpListener::bind(("127.0.0.1", a[3].parse()?))?;
    println!("[{:.2}] ready", start.elapsed().as_secs_f64());
    let mut done = vec![];
    for c in l.incoming() {
        let c = c?;
        let mut line = String::new();
        BufReader::new(c.try_clone()?).read_line(&mut line)?;
        if line.contains("/quit") {
            break;
        }
        let skip = line
            .split_once("from=")
            .and_then(|(_, r)| r.split_whitespace().next()?.parse().ok())
            .unwrap_or(0);
        let (i, t, g) = (
            usize::from(line.contains(" /1")),
            tracks.clone(),
            agent.clone(),
        );
        done.push(std::thread::spawn(move || {
            let name = ["video", "audio"][i];
            if let Err(e) = serve(&g, &t[i], c, name, skip, start) {
                println!("{name}: stopped: {e}");
            }
        }));
    }
    unsafe { wv_close() };
    std::process::exit(0)
}
