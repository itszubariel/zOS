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

