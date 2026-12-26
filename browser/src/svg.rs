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

