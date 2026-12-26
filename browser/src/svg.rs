use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

const ONE: i32 = 1 << 16;
const MAX_DIM: i32 = 1200;
const MAX_NODES: usize = 4000;

#[derive(Clone, Copy)]
struct M {
    a: i32,
    b: i32,
    c: i32,
    d: i32,
    e: i32,
    f: i32,
}

fn mul(x: i32, y: i32) -> i32 {
    ((x as i64 * y as i64) >> 16) as i32
}

impl M {
    const ID: M = M { a: ONE, b: 0, c: 0, d: ONE, e: 0, f: 0 };
    fn then(&self, o: &M) -> M {
        M {
            a: mul(self.a, o.a) + mul(self.c, o.b),
            b: mul(self.b, o.a) + mul(self.d, o.b),
            c: mul(self.a, o.c) + mul(self.c, o.d),
            d: mul(self.b, o.c) + mul(self.d, o.d),
            e: mul(self.a, o.e) + mul(self.c, o.f) + self.e,
            f: mul(self.b, o.e) + mul(self.d, o.f) + self.f,
        }
    }
    fn apply(&self, x: i32, y: i32) -> (i32, i32) {
        (mul(self.a, x) + mul(self.c, y) + self.e, mul(self.b, x) + mul(self.d, y) + self.f)
    }
}

fn num(s: &str) -> Option<i32> {
    let s = s.trim();
    let (neg, s) = match s.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, s.strip_prefix('+').unwrap_or(s)),
    };
    let mut int: i64 = 0;
    let mut frac: i64 = 0;
    let mut scale: i64 = 1;
    let mut seen = false;
    let mut dot = false;
    for ch in s.chars() {
        match ch {
            '0'..='9' => {
                seen = true;
                if dot {
                    if scale < 1_000_000 {
                        frac = frac * 10 + (ch as i64 - 48);
                        scale *= 10;
                    }
                } else {
                    int = (int * 10 + (ch as i64 - 48)).min(30000);
                }
            }
            '.' if !dot => dot = true,
            _ => break,
        }
    }
    if !seen {
        return None;
    }
    let v = int * ONE as i64 + frac * ONE as i64 / scale;
    Some(if neg { -(v as i32) } else { v as i32 })
}

fn length(s: &str) -> Option<i32> {
    let t = s.trim();
    if t.ends_with('%') {
        return None;
    }
    let n = num(t)?;
    Some(if t.ends_with("pt") { n * 4 / 3 } else if t.ends_with("em") { n * 16 } else { n })
}

fn numbers(s: &str) -> Vec<i32> {
    let mut out = Vec::new();
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if c.is_ascii_digit() || c == b'-' || c == b'+' || c == b'.' {
            let st = i;
            i += 1;
            let mut dot = c == b'.';
            while i < b.len() && (b[i].is_ascii_digit() || (b[i] == b'.' && !dot)) {
                if b[i] == b'.' {
                    dot = true;
                }
                i += 1;
            }
            if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
                i += 1;
                if i < b.len() && (b[i] == b'-' || b[i] == b'+') {
                    i += 1;
                }
                while i < b.len() && b[i].is_ascii_digit() {
                    i += 1;
                }
            }
            if let Some(n) = num(&s[st..i]) {
                out.push(n);
            }
        } else {
            i += 1;
        }
    }
    out
}

fn color(s: &str) -> Option<Option<u32>> {
    let t = s.trim().to_ascii_lowercase();
    if t == "none" || t == "transparent" {
        return Some(None);
    }
    if let Some(h) = t.strip_prefix('#') {
        let v = u32::from_str_radix(h, 16).ok()?;
        return Some(Some(match h.len() {
            3 => ((v >> 8 & 15) * 17) << 16 | ((v >> 4 & 15) * 17) << 8 | (v & 15) * 17,
            6 => v,
            _ => return None,
        }));
    }
    if let Some(r) = t.strip_prefix("rgb(").and_then(|r| r.strip_suffix(')')) {
        let parts: Vec<u32> = r.split(',').filter_map(|p| {
            let p = p.trim();
            if let Some(pc) = p.strip_suffix('%') { pc.parse::<f32>().ok().map(|v| (v * 2.55) as u32) } else { p.parse::<u32>().ok() }
        }).collect();
        if parts.len() >= 3 {
            return Some(Some(parts[0].min(255) << 16 | parts[1].min(255) << 8 | parts[2].min(255)));
        }
        return None;
    }
    Some(Some(match t.as_str() {
        "black" => 0x000000,
        "white" => 0xffffff,
        "red" => 0xff0000,
        "green" => 0x008000,
        "lime" => 0x00ff00,
        "blue" => 0x0000ff,
        "yellow" => 0xffff00,
        "orange" => 0xffa500,
        "purple" => 0x800080,
        "gray" | "grey" => 0x808080,
        "silver" => 0xc0c0c0,
        "navy" => 0x000080,
        "teal" => 0x008080,
        "maroon" => 0x800000,
        "cyan" | "aqua" => 0x00ffff,
        "magenta" | "fuchsia" => 0xff00ff,
        "pink" => 0xffc0cb,
        "brown" => 0xa52a2a,
        "currentcolor" => 0x000000,
        _ => return None,
    }))
}

fn attr(attrs: &str, name: &str) -> Option<String> {
    let b = attrs.as_bytes();
    let mut from = 0;
    while let Some(p) = attrs[from..].find(name) {
        let s = from + p;
        let e = s + name.len();
        let before = s == 0 || b[s - 1].is_ascii_whitespace();
        let rest = attrs[e..].trim_start();
        if before && rest.starts_with('=') {
            let v = rest[1..].trim_start();
            let q = v.chars().next()?;
            if q == '"' || q == '\'' {
                return v[1..].split(q).next().map(|x| x.to_string());
            }
        }
        from = e;
    }
    None
}

#[derive(Clone)]
struct Paint {
    fill: Option<u32>,
    stroke: Option<u32>,
    sw: i32,
    fill_a: i32,
    stroke_a: i32,
    opacity: i32,
}

type Poly = Vec<(i32, i32)>;

struct Canvas {
    w: usize,
    h: usize,
    px: Vec<u8>,
}

fn flatten_cubic(out: &mut Poly, p0: (i32, i32), p1: (i32, i32), p2: (i32, i32), p3: (i32, i32)) {
    let n = 12;
    for i in 1..=n {
        let t = (i * ONE) / n;
        let u = ONE - t;
        let (b0, b1, b2, b3) = (mul(mul(u, u), u), 3 * mul(mul(u, u), t), 3 * mul(mul(t, t), u), mul(mul(t, t), t));
        out.push((
            mul(b0, p0.0) + mul(b1, p1.0) + mul(b2, p2.0) + mul(b3, p3.0),
            mul(b0, p0.1) + mul(b1, p1.1) + mul(b2, p2.1) + mul(b3, p3.1),
        ));
    }
}

fn ellipse(cx: i32, cy: i32, rx: i32, ry: i32) -> Poly {
    let k = 36195;
    let (kx, ky) = (mul(rx, k), mul(ry, k));
    let mut p = vec![(cx + rx, cy)];
    flatten_cubic(&mut p, (cx + rx, cy), (cx + rx, cy + ky), (cx + kx, cy + ry), (cx, cy + ry));
    flatten_cubic(&mut p, (cx, cy + ry), (cx - kx, cy + ry), (cx - rx, cy + ky), (cx - rx, cy));
    flatten_cubic(&mut p, (cx - rx, cy), (cx - rx, cy - ky), (cx - kx, cy - ry), (cx, cy - ry));
    flatten_cubic(&mut p, (cx, cy - ry), (cx + kx, cy - ry), (cx + rx, cy - ky), (cx + rx, cy));
    p
}

fn path(d: &str) -> Vec<(Poly, bool)> {
    let mut out: Vec<(Poly, bool)> = Vec::new();
    let mut cur: Poly = Vec::new();
    let (mut x, mut y, mut sx, mut sy) = (0, 0, 0, 0);
    let (mut lcx, mut lcy) = (0, 0);
    let mut prev = ' ';
    let b = d.as_bytes();
    let mut i = 0;
    while i < b.len() {
        let c = b[i] as char;
        if !c.is_ascii_alphabetic() {
            i += 1;
            continue;
        }
        let mut j = i + 1;
        while j < b.len() {
            let ch = b[j];
            if ch.is_ascii_alphabetic() && !((ch == b'e' || ch == b'E') && b[j - 1].is_ascii_digit()) {
                break;
            }
            j += 1;
        }
        let nums = numbers(&d[i + 1..j]);
        i = j;
        let rel = c.is_ascii_lowercase();
        let up = c.to_ascii_uppercase();
        let need = match up {
            'M' | 'L' | 'T' => 2,
            'H' | 'V' => 1,
            'C' => 6,
            'S' | 'Q' => 4,
            'A' => 7,
            _ => 0,
        };
        let mut k = 0;
        let mut first = true;
        loop {
            if up == 'Z' {
                if !cur.is_empty() {
                    out.push((core::mem::take(&mut cur), true));
                }
                x = sx;
                y = sy;
                prev = 'Z';
                break;
            }
            if k + need > nums.len() || need == 0 {
                break;
            }
            let n = &nums[k..k + need];
            k += need;
            let (ox, oy) = if rel { (x, y) } else { (0, 0) };
            match up {
                'M' if first => {
                    if !cur.is_empty() {
                        out.push((core::mem::take(&mut cur), false));
                    }
                    x = ox + n[0];
                    y = oy + n[1];
                    sx = x;
                    sy = y;
                    cur.push((x, y));
                }
                'M' | 'L' => {
                    x = ox + n[0];
                    y = oy + n[1];
                    if cur.is_empty() {
                        cur.push((sx, sy));
                    }
                    cur.push((x, y));
                }
                'H' => {
                    x = if rel { x + n[0] } else { n[0] };
                    cur.push((x, y));
                }
                'V' => {
                    y = if rel { y + n[0] } else { n[0] };
                    cur.push((x, y));
                }
                'C' | 'S' | 'Q' | 'T' => {
                    if cur.is_empty() {
                        cur.push((x, y));
                    }
                    let p0 = (x, y);
                    let (c1, c2, p3);
                    match up {
                        'C' => {
                            c1 = (ox + n[0], oy + n[1]);
                            c2 = (ox + n[2], oy + n[3]);
                            p3 = (ox + n[4], oy + n[5]);
                        }
                        'S' => {
                            c1 = if matches!(prev, 'C' | 'S') { (2 * x - lcx, 2 * y - lcy) } else { p0 };
                            c2 = (ox + n[0], oy + n[1]);
                            p3 = (ox + n[2], oy + n[3]);
                        }
                        'Q' => {
                            let q = (ox + n[0], oy + n[1]);
                            p3 = (ox + n[2], oy + n[3]);
                            c1 = (p0.0 + (q.0 - p0.0) * 2 / 3, p0.1 + (q.1 - p0.1) * 2 / 3);
                            c2 = (p3.0 + (q.0 - p3.0) * 2 / 3, p3.1 + (q.1 - p3.1) * 2 / 3);
                            lcx = q.0;
                            lcy = q.1;
                        }
                        _ => {
                            let q = if matches!(prev, 'Q' | 'T') { (2 * x - lcx, 2 * y - lcy) } else { p0 };
                            p3 = (ox + n[0], oy + n[1]);
                            c1 = (p0.0 + (q.0 - p0.0) * 2 / 3, p0.1 + (q.1 - p0.1) * 2 / 3);
                            c2 = (p3.0 + (q.0 - p3.0) * 2 / 3, p3.1 + (q.1 - p3.1) * 2 / 3);
                            lcx = q.0;
                            lcy = q.1;
                        }
                    }
                    if matches!(up, 'C' | 'S') {
                        lcx = c2.0;
                        lcy = c2.1;
                    }
                    flatten_cubic(&mut cur, p0, c1, c2, p3);
                    x = p3.0;
                    y = p3.1;
                }
                'A' => {
                    x = ox + n[5];
                    y = oy + n[6];
                    if cur.is_empty() {
                        cur.push((sx, sy));
                    }
                    cur.push((x, y));
                }
                _ => break,
            }
            first = false;
            prev = up;
        }
        if up != 'Z' {
            prev = up;
        }
    }
    if !cur.is_empty() {
        out.push((cur, false));
    }
    out
}

