use alloc::vec;
use alloc::vec::Vec;

const MAX_PIXELS: usize = 16_000_000;

const DISTANCE_MAP: [(i8, i8); 120] = [
    (0, 1), (1, 0), (1, 1), (-1, 1), (0, 2), (2, 0), (1, 2), (-1, 2), (2, 1), (-2, 1), (2, 2), (-2, 2),
    (0, 3), (3, 0), (1, 3), (-1, 3), (3, 1), (-3, 1), (2, 3), (-2, 3), (3, 2), (-3, 2), (0, 4), (4, 0),
    (1, 4), (-1, 4), (4, 1), (-4, 1), (3, 3), (-3, 3), (2, 4), (-2, 4), (4, 2), (-4, 2), (0, 5), (3, 4),
    (-3, 4), (4, 3), (-4, 3), (5, 0), (1, 5), (-1, 5), (5, 1), (-5, 1), (2, 5), (-2, 5), (5, 2), (-5, 2),
    (4, 4), (-4, 4), (3, 5), (-3, 5), (5, 3), (-5, 3), (0, 6), (6, 0), (1, 6), (-1, 6), (6, 1), (-6, 1),
    (2, 6), (-2, 6), (6, 2), (-6, 2), (4, 5), (-4, 5), (5, 4), (-5, 4), (3, 6), (-3, 6), (6, 3), (-6, 3),
    (0, 7), (7, 0), (1, 7), (-1, 7), (5, 5), (-5, 5), (7, 1), (-7, 1), (4, 6), (-4, 6), (6, 4), (-6, 4),
    (2, 7), (-2, 7), (7, 2), (-7, 2), (3, 7), (-3, 7), (7, 3), (-7, 3), (5, 6), (-5, 6), (6, 5), (-6, 5),
    (8, 0), (4, 7), (-4, 7), (7, 4), (-7, 4), (8, 1), (8, 2), (6, 6), (-6, 6), (8, 3), (5, 7), (-5, 7),
    (7, 5), (-7, 5), (8, 4), (6, 7), (-6, 7), (7, 6), (-7, 6), (8, 5), (7, 7), (-7, 7), (8, 6), (8, 7),
];

struct Bits<'a> {
    b: &'a [u8],
    pos: usize,
    bad: bool,
}

impl<'a> Bits<'a> {
    fn read(&mut self, n: u32) -> u32 {
        let mut v = 0u32;
        for i in 0..n {
            let byte = self.pos >> 3;
            if byte >= self.b.len() {
                self.bad = true;
                return v;
            }
            v |= (((self.b[byte] >> (self.pos & 7)) & 1) as u32) << i;
            self.pos += 1;
        }
        v
    }
}

struct Code {
    counts: [u16; 16],
    symbols: Vec<u16>,
    single: Option<u16>,
}

impl Code {
    fn build(lengths: &[u8]) -> Option<Code> {
        let mut counts = [0u16; 16];
        for &l in lengths {
            counts[l as usize] += 1;
        }
        let used = lengths.iter().filter(|&&l| l > 0).count();
        if used == 0 {
            return None;
        }
        if used == 1 {
            let s = lengths.iter().position(|&l| l > 0)? as u16;
            return Some(Code { counts: [0; 16], symbols: Vec::new(), single: Some(s) });
        }
        counts[0] = 0;
        let mut offs = [0u16; 16];
        for i in 1..16 {
            offs[i] = offs[i - 1] + counts[i - 1];
        }
        let mut symbols = vec![0u16; used];
        for (s, &l) in lengths.iter().enumerate() {
            if l > 0 {
                symbols[offs[l as usize] as usize] = s as u16;
                offs[l as usize] += 1;
            }
        }
        let mut left: i32 = 1;
        for l in 1..16 {
            left = (left << 1) - counts[l] as i32;
            if left < 0 {
                return None;
            }
        }
        if left != 0 {
            return None;
        }
        Some(Code { counts, symbols, single: None })
    }

    fn decode(&self, br: &mut Bits) -> u16 {
        if let Some(s) = self.single {
            return s;
        }
        let (mut code, mut first, mut index) = (0i32, 0i32, 0i32);
        for len in 1..16 {
            code |= br.read(1) as i32;
            let count = self.counts[len] as i32;
            if code - count < first {
                return self.symbols[(index + (code - first)) as usize];
            }
            index += count;
            first += count;
            first <<= 1;
            code <<= 1;
            if br.bad {
                break;
            }
        }
        br.bad = true;
        0
    }
}

fn read_code(br: &mut Bits, alphabet: usize) -> Option<Code> {
    let mut lengths = vec![0u8; alphabet];
    if br.read(1) == 1 {
        let n = br.read(1) + 1;
        let first_8 = br.read(1);
        let s0 = br.read(if first_8 == 1 { 8 } else { 1 }) as usize;
        if s0 >= alphabet {
            return None;
        }
        lengths[s0] = 1;
        if n == 2 {
            let s1 = br.read(8) as usize;
            if s1 >= alphabet {
                return None;
            }
            lengths[s1] = 1;
        }
        if n == 1 {
            return Some(Code { counts: [0; 16], symbols: Vec::new(), single: Some(s0 as u16) });
        }
    } else {
        const ORDER: [usize; 19] = [17, 18, 0, 1, 2, 3, 4, 5, 16, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
        let n = br.read(4) as usize + 4;
        if n > 19 {
            return None;
        }
        let mut cl = [0u8; 19];
        for &o in ORDER.iter().take(n) {
            cl[o] = br.read(3) as u8;
        }
        let cc = Code::build(&cl)?;
        let mut max_symbol = if br.read(1) == 1 {
            let nb = 2 + 2 * br.read(3);
            2 + br.read(nb) as usize
        } else {
            alphabet
        };
        let mut sym = 0;
        let mut prev = 8u8;
        while sym < alphabet {
            if max_symbol == 0 {
                break;
            }
            max_symbol -= 1;
            let c = cc.decode(br) as usize;
            if br.bad {
                return None;
            }
            if c < 16 {
                lengths[sym] = c as u8;
                sym += 1;
                if c != 0 {
                    prev = c as u8;
                }
            } else {
                let (val, rep) = match c {
                    16 => (prev, 3 + br.read(2) as usize),
                    17 => (0, 3 + br.read(3) as usize),
                    _ => (0, 11 + br.read(7) as usize),
                };
                if sym + rep > alphabet {
                    return None;
                }
                for _ in 0..rep {
                    lengths[sym] = val;
                    sym += 1;
                }
            }
        }
    }
    Code::build(&lengths)
}

fn div_round_up(a: usize, bits: u32) -> usize {
    (a + (1 << bits) - 1) >> bits
}

struct Group {
    green: Code,
    red: Code,
    blue: Code,
    alpha: Code,
    dist: Code,
}

fn prefix_value(br: &mut Bits, sym: u32) -> u32 {
    if sym < 4 {
        return sym + 1;
    }
    let extra = (sym - 2) >> 1;
    let offset = (2 + (sym & 1)) << extra;
    offset + br.read(extra) + 1
}

fn decode_image(br: &mut Bits, w: usize, h: usize, level0: bool, transforms: &mut Vec<Transform>) -> Option<Vec<u32>> {
    let mut xsize = w;
    if level0 {
        while br.read(1) == 1 {
            let ty = br.read(2);
            if transforms.iter().any(|t| t.ty == ty) {
                return None;
            }
            match ty {
                0 | 1 => {
                    let bits = br.read(3) + 2;
                    let data = decode_image(br, div_round_up(xsize, bits), div_round_up(h, bits), false, &mut Vec::new())?;
                    transforms.push(Transform { ty, bits, data, xsize, table: Vec::new() });
                }
                2 => transforms.push(Transform { ty, bits: 0, data: Vec::new(), xsize, table: Vec::new() }),
                _ => {
                    let n = br.read(8) as usize + 1;
                    let mut table = decode_image(br, n, 1, false, &mut Vec::new())?;
                    for i in 1..n {
                        table[i] = add_px(table[i], table[i - 1]);
                    }
                    let bits = if n <= 2 { 3 } else if n <= 4 { 2 } else if n <= 16 { 1 } else { 0 };
                    transforms.push(Transform { ty, bits, data: Vec::new(), xsize, table });
                    xsize = div_round_up(xsize, bits);
                }
            }
            if br.bad {
                return None;
            }
        }
    }
    let cache_bits = if br.read(1) == 1 {
        let b = br.read(4);
        if !(1..=11).contains(&b) {
            return None;
        }
        b
    } else {
        0
    };
    let mut meta_bits = 0;
    let mut meta: Vec<u32> = Vec::new();
    let mut ngroups = 1usize;
    if level0 && br.read(1) == 1 {
        meta_bits = br.read(3) + 2;
        meta = decode_image(br, div_round_up(xsize, meta_bits), div_round_up(h, meta_bits), false, &mut Vec::new())?;
        for m in meta.iter_mut() {
            *m = (*m >> 8) & 0xffff;
            ngroups = ngroups.max(*m as usize + 1);
        }
    }
    if ngroups > 2048 {
        return None;
    }
    let cache_size = if cache_bits > 0 { 1usize << cache_bits } else { 0 };
    let mut groups = Vec::with_capacity(ngroups);
    for _ in 0..ngroups {
        let green = read_code(br, 256 + 24 + cache_size)?;
        let red = read_code(br, 256)?;
        let blue = read_code(br, 256)?;
        let alpha = read_code(br, 256)?;
        let dist = read_code(br, 40)?;
        groups.push(Group { green, red, blue, alpha, dist });
        if br.bad {
            return None;
        }
    }
    let total = xsize.checked_mul(h)?;
    if total > MAX_PIXELS {
        return None;
    }
    let mut px: Vec<u32> = Vec::with_capacity(total);
    let mut cache = vec![0u32; cache_size];
    let hash = |c: u32| ((c.wrapping_mul(0x1e35a7bd)) >> (32 - cache_bits)) as usize;
    let mut x = 0usize;
    let mut y = 0usize;
    while px.len() < total {
        if br.bad {
            return None;
        }
        let gi = if meta.is_empty() { 0 } else { meta[(y >> meta_bits) * div_round_up(xsize, meta_bits) + (x >> meta_bits)] as usize };
        let g = groups.get(gi)?;
        let code = g.green.decode(br) as u32;
        if code < 256 {
            let r = g.red.decode(br) as u32;
            let b = g.blue.decode(br) as u32;
            let a = g.alpha.decode(br) as u32;
            let c = a << 24 | r << 16 | code << 8 | b;
            px.push(c);
            if cache_bits > 0 {
                cache[hash(c)] = c;
            }
            x += 1;
            if x == xsize {
                x = 0;
                y += 1;
            }
        } else if code < 280 {
            let len = prefix_value(br, code - 256) as usize;
            let ds = g.dist.decode(br) as u32;
            let dc = prefix_value(br, ds) as usize;
            let dist = if dc > 120 {
                dc - 120
            } else {
                let (xi, yi) = DISTANCE_MAP[dc - 1];
                let d = xi as isize + yi as isize * xsize as isize;
                if d < 1 { 1 } else { d as usize }
            };
            if dist > px.len() || px.len() + len > total {
                return None;
            }
            for _ in 0..len {
                let c = px[px.len() - dist];
                px.push(c);
                if cache_bits > 0 {
                    cache[hash(c)] = c;
                }
                x += 1;
                if x == xsize {
                    x = 0;
                    y += 1;
                }
            }
        } else {
            let idx = (code - 280) as usize;
            if idx >= cache_size {
                return None;
            }
            let c = cache[idx];
            px.push(c);
            x += 1;
            if x == xsize {
                x = 0;
                y += 1;
            }
        }
    }
    Some(px)
}

struct Transform {
    ty: u32,
    bits: u32,
    data: Vec<u32>,
    xsize: usize,
    table: Vec<u32>,
}

fn add_px(a: u32, b: u32) -> u32 {
    let ag = (a & 0xff00ff00).wrapping_add(b & 0xff00ff00) & 0xff00ff00;
    let rb = (a & 0x00ff00ff).wrapping_add(b & 0x00ff00ff) & 0x00ff00ff;
    ag | rb
}

fn avg2(a: u32, b: u32) -> u32 {
    let mut o = 0;
    for s in [0, 8, 16, 24] {
        o |= ((((a >> s) & 255) + ((b >> s) & 255)) / 2) << s;
    }
    o
}

fn clamp8(v: i32) -> u32 {
    v.clamp(0, 255) as u32
}

fn predict(mode: u32, l: u32, t: u32, tr: u32, tl: u32) -> u32 {
    match mode {
        0 | 14 | 15 => 0xff000000,
        1 => l,
        2 => t,
        3 => tr,
        4 => tl,
        5 => avg2(avg2(l, tr), t),
        6 => avg2(l, tl),
        7 => avg2(l, t),
        8 => avg2(tl, t),
        9 => avg2(t, tr),
        10 => avg2(avg2(l, tl), avg2(t, tr)),
        11 => {
            let (mut pl, mut pt) = (0i32, 0i32);
            for s in [0, 8, 16, 24] {
                let (lc, tc, tlc) = (((l >> s) & 255) as i32, ((t >> s) & 255) as i32, ((tl >> s) & 255) as i32);
                let p = lc + tc - tlc;
                pl += (p - lc).abs();
                pt += (p - tc).abs();
            }
            if pl < pt { l } else { t }
        }
        12 => {
            let mut o = 0;
            for s in [0, 8, 16, 24] {
                let v = ((l >> s) & 255) as i32 + ((t >> s) & 255) as i32 - ((tl >> s) & 255) as i32;
                o |= clamp8(v) << s;
            }
            o
        }
        _ => {
            let a = avg2(l, t);
            let mut o = 0;
            for s in [0, 8, 16, 24] {
                let ac = ((a >> s) & 255) as i32;
                let bc = ((tl >> s) & 255) as i32;
                o |= clamp8(ac + (ac - bc) / 2) << s;
            }
            o
        }
    }
}

fn inverse(t: &Transform, px: Vec<u32>, w: usize, h: usize) -> Option<(Vec<u32>, usize)> {
    match t.ty {
        0 => {
            let mut px = px;
            let bw = div_round_up(w, t.bits);
            for x in 0..w {
                px[x] = if x == 0 { add_px(px[x], 0xff000000) } else { add_px(px[x], px[x - 1]) };
            }
            for y in 1..h {
                px[y * w] = add_px(px[y * w], px[(y - 1) * w]);
                for x in 1..w {
                    let i = y * w + x;
                    let mode = (t.data[(y >> t.bits) * bw + (x >> t.bits)] >> 8) & 15;
                    let tr = px[i - w + 1];
                    let p = predict(mode, px[i - 1], px[i - w], tr, px[i - w - 1]);
                    px[i] = add_px(px[i], p);
                }
            }
            Some((px, w))
        }
        1 => {
            let mut px = px;
            let bw = div_round_up(w, t.bits);
            let d = |t: i32, c: i32| (t as i8 as i32 * c as i8 as i32) >> 5;
            for y in 0..h {
                for x in 0..w {
                    let e = t.data[(y >> t.bits) * bw + (x >> t.bits)];
                    let (g2r, g2b, r2b) = ((e & 255) as i32, ((e >> 8) & 255) as i32, ((e >> 16) & 255) as i32);
                    let i = y * w + x;
                    let c = px[i];
                    let (green, mut red, mut blue) = (((c >> 8) & 255) as i32, ((c >> 16) & 255) as i32, (c & 255) as i32);
                    red = (red + d(g2r, green)) & 255;
                    blue = (blue + d(g2b, green)) & 255;
                    blue = (blue + d(r2b, red)) & 255;
                    px[i] = (c & 0xff00ff00) | (red as u32) << 16 | blue as u32;
                }
            }
            Some((px, w))
        }
        2 => {
            let mut px = px;
            for c in px.iter_mut() {
                let g = (*c >> 8) & 255;
                let r = (((*c >> 16) & 255) + g) & 255;
                let b = ((*c & 255) + g) & 255;
                *c = (*c & 0xff00ff00) | r << 16 | b;
            }
            Some((px, w))
        }
        _ => {
            let full = t.xsize;
            let per = 1usize << t.bits;
            let bpp = 8 >> t.bits;
            let mask = (1u32 << bpp) - 1;
            let mut out = vec![0u32; full * h];
            for y in 0..h {
                for x in 0..full {
                    let packed = (px[y * w + (x >> t.bits)] >> 8) & 255;
                    let idx = if t.bits == 0 { packed } else { (packed >> ((x & (per - 1)) as u32 * bpp)) & mask } as usize;
                    out[y * full + x] = t.table.get(idx).copied().unwrap_or(0);
                }
            }
            Some((out, full))
        }
    }
}

pub fn decode(bytes: &[u8]) -> Option<(usize, usize, Vec<u8>)> {
    if bytes.len() < 20 || &bytes[..4] != b"RIFF" || &bytes[8..12] != b"WEBP" {
        return None;
    }
    let mut i = 12;
    let mut payload: Option<&[u8]> = None;
    while i + 8 <= bytes.len() {
        let tag = &bytes[i..i + 4];
        let n = u32::from_le_bytes([bytes[i + 4], bytes[i + 5], bytes[i + 6], bytes[i + 7]]) as usize;
        let end = (i + 8 + n).min(bytes.len());
        if tag == b"VP8L" {
            payload = Some(&bytes[i + 8..end]);
            break;
        }
        i = i + 8 + n + (n & 1);
    }
    let p = payload?;
    if p.len() < 5 || p[0] != 0x2f {
        return None;
    }
    let mut br = Bits { b: p, pos: 8, bad: false };
    let w = br.read(14) as usize + 1;
    let h = br.read(14) as usize + 1;
    let alpha_used = br.read(1) == 1;
    if br.read(3) != 0 || w * h > MAX_PIXELS {
        return None;
    }
    let mut transforms: Vec<Transform> = Vec::new();
    let mut px = decode_image(&mut br, w, h, true, &mut transforms)?;
    let mut cw = transforms.iter().filter(|t| t.ty == 3).fold(w, |acc, t| div_round_up(acc, t.bits));
    for t in transforms.iter().rev() {
        let (np, nw) = inverse(t, px, cw, h)?;
        px = np;
        cw = nw;
    }
    if cw != w || px.len() < w * h {
        return None;
    }
    let mut out = Vec::with_capacity(w * h * 4);
    for c in px.iter().take(w * h) {
        out.extend_from_slice(&[(c >> 16) as u8, (c >> 8) as u8, *c as u8, if alpha_used { (c >> 24) as u8 } else { 255 }]);
    }
    Some((w, h, out))
}
