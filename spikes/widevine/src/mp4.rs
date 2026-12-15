// SPDX-License-Identifier: GPL-3.0-only
//! Just enough fragmented MP4: rewrites an encrypted init segment as clear, and lists a fragment's samples.
pub fn u32_at(b: &[u8], o: usize) -> u32 {
    u32::from_be_bytes(b[o..o + 4].try_into().unwrap())
}
fn u16_at(b: &[u8], o: usize) -> u16 {
    u16::from_be_bytes(b[o..o + 2].try_into().unwrap())
}
/// Boxes in `b[from..to]`: (type, start, body start, end).
pub fn boxes(b: &[u8], from: usize, to: usize) -> Vec<([u8; 4], usize, usize, usize)> {
    let (mut o, mut v) = (from, vec![]);
    while o + 8 <= to {
        let (mut n, mut h) = (u32_at(b, o) as usize, 8);
        if n == 1 {
            if o + 16 > to {
                break;
            }
            n = u64::from_be_bytes(b[o + 8..o + 16].try_into().unwrap()) as usize;
            h = 16;
        }
        if n == 0 {
            n = to - o;
        }
        if n < h {
            break;
        }
        v.push((
            b[o + 4..o + 8].try_into().unwrap(),
            o,
            o + h,
            (o + n).min(to),
        ));
        o += n;
    }
    v
}
#[derive(Debug, Default, Clone)]
pub struct Protection {
    pub scheme: String,
    pub kid: [u8; 16],
    pub iv_size: usize,
    pub constant_iv: Vec<u8>,
    pub crypt: u32,
    pub skip: u32,
    pub pssh: Vec<Vec<u8>>,
}
const WIDEVINE: [u8; 16] = [
    0xed, 0xef, 0x8b, 0xa9, 0x79, 0xd6, 0x4a, 0xce, 0xa3, 0xc8, 0x27, 0xdc, 0xd5, 0x1d, 0x21, 0xed,
];
/// Makes the init segment clear and returns what it said about the encryption.
pub fn clear_init(b: &mut [u8]) -> Protection {
    let mut p = Protection::default();
    let end = b.len();
    walk(b, 0, end, &mut p);
    p
}
fn walk(b: &mut [u8], from: usize, to: usize, p: &mut Protection) {
    for (t, s, body, e) in boxes(b, from, to) {
        match &t {
            b"moov" | b"trak" | b"mdia" | b"minf" | b"stbl" => walk(b, body, e, p),
            b"stsd" => {
                for (t, s, body, e) in boxes(b, body + 8, e) {
                    let kids = match &t {
                        b"encv" => body + 78,
                        b"enca" => body + 28,
                        _ => continue,
                    };
                    for (t, ss, sb, se) in boxes(b, kids, e) {
                        if &t == b"sinf" {
                            let format = sinf(b, sb, se, p);
                            b[s + 4..s + 8].copy_from_slice(&format);
                            b[ss + 4..ss + 8].copy_from_slice(b"free");
                        }
                    }
                }
            }
            b"pssh" => {
                if b[body + 4..body + 20] == WIDEVINE {
                    p.pssh.push(b[s..e].to_vec());
                }
                b[s + 4..s + 8].copy_from_slice(b"free");
            }
            _ => {}
        }
    }
}
fn sinf(b: &[u8], from: usize, to: usize, p: &mut Protection) -> [u8; 4] {
    let mut format = *b"free";
    for (t, _, body, e) in boxes(b, from, to) {
        match &t {
            b"frma" => format = b[body..body + 4].try_into().unwrap(),
            b"schm" => p.scheme = String::from_utf8_lossy(&b[body + 4..body + 8]).into_owned(),
            b"schi" => {
                for (t, _, c, _) in boxes(b, body, e) {
                    if &t == b"tenc" {
                        if b[c] > 0 {
                            p.crypt = (b[c + 5] >> 4).into();
                            p.skip = (b[c + 5] & 15).into();
                        }
                        p.iv_size = b[c + 7].into();
                        p.kid = b[c + 8..c + 24].try_into().unwrap();
                        if p.iv_size == 0 {
                            let n = b[c + 24] as usize;
                            p.constant_iv = b[c + 25..c + 25 + n].to_vec();
                        }
                    }
                }
            }
            _ => {}
        }
    }
    format
}
pub struct Sample {
    pub at: usize,
    pub size: usize,
    pub iv: [u8; 16],
    pub sub: Vec<u32>,
}
/// The encrypted samples of one moof+mdat segment; its encryption boxes become `free`.
pub fn samples(b: &mut [u8], p: &Protection) -> Result<Vec<Sample>, String> {
    let mut out = vec![];
    for (t, moof, body, e) in boxes(b, 0, b.len()) {
        if &t != b"moof" {
            continue;
        }
        for (t, _, body, e) in boxes(b, body, e) {
            if &t != b"traf" {
                continue;
            }
            traf(b, moof, body, e, p, &mut out)?;
        }
    }
    Ok(out)
}
fn traf(
    b: &mut [u8],
    moof: usize,
    from: usize,
    to: usize,
    p: &Protection,
    out: &mut Vec<Sample>,
) -> Result<(), String> {
    let (mut default, mut base, mut sizes, mut aux, mut protected) =
        (0, moof, vec![], vec![], false);
    for (t, s, c, _) in boxes(b, from, to) {
        let flags = u32_at(b, c) & 0xff_ffff;
        match &t {
            b"tfhd" => {
                let mut o = c + 8;
                if flags & 1 != 0 {
                    base = u64::from_be_bytes(b[o..o + 8].try_into().unwrap()) as usize;
                    return Err(format!("absolute base offset {base}"));
                }
                if flags & 2 != 0 {
                    o += 4
                }
                if flags & 8 != 0 {
                    o += 4
                }
                if flags & 16 != 0 {
                    default = u32_at(b, o) as usize;
                }
            }
            b"trun" => {
                let n = u32_at(b, c + 4);
                let mut o = c + 8;
                let mut at = base;
                if flags & 1 != 0 {
                    at = (base as i64 + i64::from(u32_at(b, o) as i32)) as usize;
                    o += 4;
                }
                if flags & 4 != 0 {
                    o += 4;
                }
                for _ in 0..n {
                    if flags & 0x100 != 0 {
                        o += 4;
                    }
                    let mut z = default;
                    if flags & 0x200 != 0 {
                        z = u32_at(b, o) as usize;
                        o += 4;
                    }
                    if flags & 0x400 != 0 {
                        o += 4;
                    }
                    if flags & 0x800 != 0 {
                        o += 4;
                    }
                    sizes.push((at, z));
                    at += z;
                }
            }
            b"senc" => {
                protected = true;
                let n = u32_at(b, c + 4);
                let mut o = c + 8;
                for _ in 0..n {
                    let mut iv = [0; 16];
                    if p.iv_size > 0 {
                        iv[..p.iv_size].copy_from_slice(&b[o..o + p.iv_size]);
                        o += p.iv_size;
                    } else {
                        iv[..p.constant_iv.len()].copy_from_slice(&p.constant_iv);
                    }
                    let mut sub = vec![];
                    if flags & 2 != 0 {
                        let k = u16_at(b, o);
                        o += 2;
                        for _ in 0..k {
                            sub.extend([u16_at(b, o).into(), u32_at(b, o + 2)]);
                            o += 6;
                        }
                    }
                    aux.push((iv, sub));
                }
            }
            b"sgpd" | b"sbgp" | b"saiz" | b"saio" => {}
            _ => continue,
        }
        if matches!(&t, b"senc" | b"sgpd" | b"sbgp" | b"saiz" | b"saio") {
            b[s + 4..s + 8].copy_from_slice(b"free");
        }
    }
    if protected {
        if aux.len() != sizes.len() {
            return Err(format!(
                "{} samples, {} encryption entries",
                sizes.len(),
                aux.len()
            ));
        }
        out.extend(
            sizes
                .into_iter()
                .zip(aux)
                .map(|((at, size), (iv, sub))| Sample { at, size, iv, sub }),
        );
    }
    Ok(())
}
/// Segment byte ranges from a `sidx` box at `s..e` (body at `c`).
pub fn sidx(b: &[u8], c: usize, e: usize) -> Vec<(u64, u64)> {
    let v = b[c];
    let (first, mut o) = if v == 0 {
        (u64::from(u32_at(b, c + 16)), c + 20)
    } else {
        (
            u64::from_be_bytes(b[c + 20..c + 28].try_into().unwrap()),
            c + 28,
        )
    };
    let n = u16_at(b, o + 2);
    o += 4;
    let mut at = e as u64 + first;
    (0..n)
        .map(|_| {
            let z = u64::from(u32_at(b, o) & 0x7fff_ffff);
            o += 12;
            at += z;
            (at - z, at - 1)
        })
        .collect()
}
