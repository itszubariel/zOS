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

