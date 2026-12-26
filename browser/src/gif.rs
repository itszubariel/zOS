use alloc::vec;
use alloc::vec::Vec;

struct Reader<'a> {
    b: &'a [u8],
    i: usize,
}

impl<'a> Reader<'a> {
    fn u8(&mut self) -> Option<u8> {
        let v = *self.b.get(self.i)?;
        self.i += 1;
        Some(v)
    }
    fn u16(&mut self) -> Option<usize> {
        let lo = self.u8()? as usize;
        let hi = self.u8()? as usize;
        Some(lo | hi << 8)
    }
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let s = self.b.get(self.i..self.i.checked_add(n)?)?;
        self.i += n;
        Some(s)
    }
    fn blocks(&mut self) -> Option<Vec<u8>> {
        let mut out = Vec::new();
        loop {
            let n = self.u8()? as usize;
            if n == 0 {
                return Some(out);
            }
            out.extend_from_slice(self.take(n)?);
        }
    }
}

fn lzw(data: &[u8], min: u8, want: usize) -> Vec<u8> {
    let clear = 1usize << min;
    let end = clear + 1;
    let mut prefix = vec![0u16; 4096];
    let mut suffix = vec![0u8; 4096];
    let mut stack: Vec<u8> = Vec::new();
    let mut out = Vec::with_capacity(want);
    let mut size = min as usize + 1;
    let mut next = end + 1;
    let mut prev: Option<usize> = None;
    let (mut acc, mut bits, mut pos) = (0u32, 0usize, 0usize);
    for i in 0..clear {
        suffix[i] = i as u8;
    }
    while out.len() < want {
        while bits < size {
            let Some(&b) = data.get(pos) else { return out };
            acc |= (b as u32) << bits;
            bits += 8;
            pos += 1;
        }
        let code = (acc & ((1 << size) - 1)) as usize;
        acc >>= size;
        bits -= size;
        if code == clear {
            size = min as usize + 1;
            next = end + 1;
            prev = None;
            continue;
        }
        if code == end {
            break;
        }
        let first;
        match prev {
            None => {
                if code >= clear {
                    break;
                }
                out.push(code as u8);
                prev = Some(code);
                continue;
            }
            Some(p) => {
                let mut c = if code < next { code } else if code == next { p } else { break };
                stack.clear();
                while c >= clear {
                    stack.push(suffix[c]);
                    c = prefix[c] as usize;
                }
                stack.push(c as u8);
                first = c as u8;
                if code == next {
                    stack.insert(0, first);
                }
                while let Some(b) = stack.pop() {
                    out.push(b);
                }
                if next < 4096 {
                    prefix[next] = p as u16;
                    suffix[next] = first;
                    next += 1;
                    if next == (1 << size) && size < 12 {
                        size += 1;
                    }
                }
                prev = Some(code);
            }
        }
    }
    out
}

pub fn decode(bytes: &[u8]) -> Option<(usize, usize, Vec<u8>)> {
    if !(bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a")) {
        return None;
    }
    let mut r = Reader { b: bytes, i: 6 };
    let (sw, sh) = (r.u16()?, r.u16()?);
    let flags = r.u8()?;
    r.u8()?;
    r.u8()?;
    if sw == 0 || sh == 0 || sw * sh > 16_000_000 {
        return None;
    }
    let global: Vec<u8> = if flags & 0x80 != 0 { r.take(3 << ((flags & 7) + 1))?.to_vec() } else { Vec::new() };
    let mut trans: Option<u8> = None;
    let mut canvas = vec![0u8; sw * sh * 4];
    loop {
        match r.u8()? {
            0x21 => {
                let label = r.u8()?;
                if label == 0xf9 {
                    let d = r.blocks()?;
                    if d.len() >= 4 && d[0] & 1 != 0 {
                        trans = Some(d[3]);
                    }
                } else {
                    r.blocks()?;
                }
            }
            0x2c => {
                let (left, top, w, h) = (r.u16()?, r.u16()?, r.u16()?, r.u16()?);
                let f = r.u8()?;
                let local: Vec<u8> = if f & 0x80 != 0 { r.take(3 << ((f & 7) + 1))?.to_vec() } else { Vec::new() };
                let pal = if f & 0x80 != 0 { &local } else { &global };
                let min = r.u8()?;
                if !(1..=11).contains(&min) {
                    return None;
                }
                let data = r.blocks()?;
                let idx = lzw(&data, min, w * h);
                let rows: Vec<usize> = if f & 0x40 != 0 {
                    let mut v = Vec::new();
                    for (start, step) in [(0, 8), (4, 8), (2, 4), (1, 2)] {
                        let mut y = start;
                        while y < h {
                            v.push(y);
                            y += step;
                        }
                    }
                    v
                } else {
                    (0..h).collect()
                };
                for (n, y) in rows.iter().enumerate() {
                    for x in 0..w {
                        let Some(&c) = idx.get(n * w + x) else { continue };
                        if Some(c) == trans || (c as usize) * 3 + 2 >= pal.len() {
                            continue;
                        }
                        let (cx, cy) = (left + x, top + y);
                        if cx >= sw || cy >= sh {
                            continue;
                        }
                        let o = (cy * sw + cx) * 4;
                        canvas[o] = pal[c as usize * 3];
                        canvas[o + 1] = pal[c as usize * 3 + 1];
                        canvas[o + 2] = pal[c as usize * 3 + 2];
                        canvas[o + 3] = 255;
                    }
                }
                return Some((sw, sh, canvas));
            }
            _ => return None,
        }
    }
}
