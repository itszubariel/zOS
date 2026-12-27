use super::super::{keyboard, mouse, pit};
use alloc::vec::Vec;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Keyboard,
    Mouse,
    Pointer(u8),
}

const MODS: [(u8, u8, bool); 8] = [
    (0x01, 0x1d, false),
    (0x02, 0x2a, false),
    (0x04, 0x38, false),
    (0x08, 0x5b, true),
    (0x10, 0x1d, true),
    (0x20, 0x36, false),
    (0x40, 0x38, true),
    (0x80, 0x5c, true),
];

const REPEAT_DELAY: u64 = 500;
const REPEAT_RATE: u64 = 35;

static mut PREV_MODS: u8 = 0;
static mut PREV_KEYS: [u8; 6] = [0; 6];
static mut HELD: Option<(u8, bool)> = None;
static mut NEXT_REPEAT: u64 = 0;

fn scancode(usage: u8) -> Option<(u8, bool)> {
    const LETTERS: [u8; 26] = [
        0x1e, 0x30, 0x2e, 0x20, 0x12, 0x21, 0x22, 0x23, 0x17, 0x24, 0x25, 0x26, 0x32, 0x31, 0x18, 0x19, 0x10, 0x13, 0x1f, 0x14, 0x16, 0x2f, 0x11, 0x2d, 0x15, 0x2c,
    ];
    Some(match usage {
        0x04..=0x1d => (LETTERS[(usage - 0x04) as usize], false),
        0x1e..=0x26 => (usage - 0x1e + 0x02, false),
        0x27 => (0x0b, false),
        0x28 => (0x1c, false),
        0x29 => (0x01, false),
        0x2a => (0x0e, false),
        0x2b => (0x0f, false),
        0x2c => (0x39, false),
        0x2d => (0x0c, false),
        0x2e => (0x0d, false),
        0x2f => (0x1a, false),
        0x30 => (0x1b, false),
        0x31 | 0x32 => (0x2b, false),
        0x33 => (0x27, false),
        0x34 => (0x28, false),
        0x35 => (0x29, false),
        0x36 => (0x33, false),
        0x37 => (0x34, false),
        0x38 => (0x35, false),
        0x39 => (0x3a, false),
        0x3a..=0x43 => (usage - 0x3a + 0x3b, false),
        0x44 => (0x57, false),
        0x45 => (0x58, false),
        0x4a => (0x47, true),
        0x4b => (0x49, true),
        0x4c => (0x53, true),
        0x4d => (0x4f, true),
        0x4e => (0x51, true),
        0x4f => (0x4d, true),
        0x50 => (0x4b, true),
        0x51 => (0x50, true),
        0x52 => (0x48, true),
        0x58 => (0x1c, true),
        _ => return None,
    })
}

fn send(code: u8, ext: bool, release: bool) {
    if ext {
        keyboard::inject(0xE0);
    }
    keyboard::inject(if release { code | 0x80 } else { code });
}

pub fn report(kind: Kind, d: &[u8]) {
    match kind {
        Kind::Keyboard => keyboard_report(d),
        Kind::Mouse => mouse_report(d),
        Kind::Pointer(i) => pointer_report(i as usize, d),
    }
}

fn keyboard_report(d: &[u8]) {
    if d.len() < 8 {
        return;
    }
    unsafe {
        let mods = d[0];
        let changed = mods ^ PREV_MODS;
        for (bit, code, ext) in MODS {
            if changed & bit != 0 {
                send(code, ext, mods & bit == 0);
            }
        }
        PREV_MODS = mods;
        let keys = &d[2..8];
        if keys[0] == 1 {
            return;
        }
        for &k in PREV_KEYS.iter() {
            if k > 3 && !keys.contains(&k) {
                if let Some((c, e)) = scancode(k) {
                    send(c, e, true);
                    if HELD == Some((c, e)) {
                        HELD = None;
                    }
                }
            }
        }
        for &k in keys {
            if k > 3 && !PREV_KEYS.contains(&k) {
                if let Some((c, e)) = scancode(k) {
                    send(c, e, false);
                    if !matches!(c, 0x3a) {
                        HELD = Some((c, e));
                        NEXT_REPEAT = pit::ms() + REPEAT_DELAY;
                    }
                }
            }
        }
        PREV_KEYS.copy_from_slice(keys);
    }
}

fn mouse_report(d: &[u8]) {
    if d.len() < 3 {
        return;
    }
    let wheel = if d.len() >= 4 { -(d[3] as i8 as i32) } else { 0 };
    mouse::inject(d[1] as i8 as i32, d[2] as i8 as i32, wheel, d[0] & 7);
}

pub fn tick() {
    unsafe {
        if let Some((c, e)) = HELD {
            let now = pit::ms();
            if now >= NEXT_REPEAT {
                NEXT_REPEAT = now + REPEAT_RATE;
                send(c, e, false);
            }
        }
    }
}

pub fn released() {
    unsafe {
        HELD = None;
        PREV_KEYS = [0; 6];
        PREV_MODS = 0;
    }
}

#[derive(Clone, Copy)]
pub struct Axis {
    pub off: u32,
    pub bits: u32,
    pub min: i32,
    pub max: i32,
}

#[derive(Clone)]
pub struct Layout {
    pub id: Option<u8>,
    pub x: Axis,
    pub y: Axis,
    pub wheel: Option<Axis>,
    pub btn_off: u32,
    pub btn_count: u32,
    pub absolute: bool,
}

static mut LAYOUTS: Vec<Layout> = Vec::new();

pub fn add_layout(l: Layout) -> Option<u8> {
    let v = unsafe { &mut *(&raw mut LAYOUTS) };
    if v.len() >= 16 {
        return None;
    }
    v.push(l);
    Some((v.len() - 1) as u8)
}

fn signed(v: u32, size: u32) -> i32 {
    match size {
        1 => v as u8 as i8 as i32,
        2 => v as u16 as i16 as i32,
        _ => v as i32,
    }
}

pub fn parse_descriptor(d: &[u8]) -> Option<Layout> {
    let (mut page, mut lmin, mut lmax, mut size, mut count) = (0u32, 0i32, 0i32, 0u32, 0u32);
    let mut rid: Option<u8> = None;
    let mut pos: Vec<(Option<u8>, u32)> = Vec::new();
    let mut cur = 0u32;
    let mut usages: Vec<u32> = Vec::new();
    let (mut umin, mut umax) = (0u32, 0u32);
    let mut found: Vec<(Option<u8>, Option<Axis>, Option<Axis>, Option<Axis>, Option<(u32, u32)>, bool)> = Vec::new();
    let mut i = 0;
    while i < d.len() {
        let b = d[i];
        if b == 0xFE {
            i += 3 + d.get(i + 1).copied().unwrap_or(0) as usize;
            continue;
        }
        let n = match b & 3 {
            3 => 4,
            k => k as usize,
        };
        if i + 1 + n > d.len() {
            break;
        }
        let mut data = 0u32;
        for k in 0..n {
            data |= (d[i + 1 + k] as u32) << (8 * k);
        }
        let ty = (b >> 2) & 3;
        let tag = b >> 4;
        match ty {
            1 => match tag {
                0 => page = data,
                1 => lmin = signed(data, n as u32),
                2 => lmax = if lmin < 0 { signed(data, n as u32) } else { data as i32 },
                7 => size = data,
                8 => {
                    if let Some(p) = pos.iter_mut().find(|p| p.0 == rid) {
                        p.1 = cur;
                    } else {
                        pos.push((rid, cur));
                    }
                    rid = Some(data as u8);
                    cur = pos.iter().find(|p| p.0 == rid).map(|p| p.1).unwrap_or(0);
                }
                9 => count = data,
                _ => {}
            },
            2 => match tag {
                0 => usages.push(data & 0xFFFF),
                1 => umin = data,
                2 => umax = data,
                _ => {}
            },
            0 => {
                if tag == 8 {
                    let rel = data & 4 != 0;
                    let constant = data & 1 != 0;
                    let slot = match found.iter().position(|f| f.0 == rid) {
                        Some(k) => k,
                        None => {
                            found.push((rid, None, None, None, None, false));
                            found.len() - 1
                        }
                    };
                    for k in 0..count.min(64) {
                        let usage = if (k as usize) < usages.len() {
                            usages[k as usize]
                        } else if umax >= umin && umax != 0 {
                            umin + k
                        } else {
                            usages.last().copied().unwrap_or(0)
                        };
                        let off = cur + k * size;
                        let axis = Axis { off, bits: size, min: lmin, max: lmax };
                        if !constant {
                            if page == 1 && usage == 0x30 && found[slot].1.is_none() {
                                found[slot].1 = Some(axis);
                                found[slot].5 = !rel;
                            } else if page == 1 && usage == 0x31 && found[slot].2.is_none() {
                                found[slot].2 = Some(axis);
                            } else if page == 1 && usage == 0x38 && rel && found[slot].3.is_none() {
                                found[slot].3 = Some(axis);
                            } else if page == 9 {
                                match found[slot].4.as_mut() {
                                    Some(b) => b.1 += 1,
                                    None => found[slot].4 = Some((off, 1)),
                                }
                            }
                        }
                    }
                    cur += count * size;
                }
                if tag != 0xA && tag != 0xC {
                    usages.clear();
                    umin = 0;
                    umax = 0;
                } else if tag == 0xA {
                    usages.clear();
                    umin = 0;
                    umax = 0;
                }
            }
            _ => {}
        }
        i += 1 + n;
    }
    for f in found {
        if let (Some(x), Some(y)) = (f.1, f.2) {
            let shift = if f.0.is_some() { 8 } else { 0 };
            let adj = |a: Axis| Axis { off: a.off + shift, ..a };
            let (btn_off, btn_count) = f.4.map(|(o, c)| (o + shift, c.min(8))).unwrap_or((0, 0));
            return Some(Layout { id: f.0, x: adj(x), y: adj(y), wheel: f.3.map(adj), btn_off, btn_count, absolute: f.5 });
        }
    }
    None
}

fn extract(d: &[u8], off: u32, bits: u32, signed_v: bool) -> Option<i32> {
    if bits == 0 || bits > 32 || ((off + bits) as usize).div_ceil(8) > d.len() {
        return None;
    }
    let mut v: u64 = 0;
    for k in 0..bits {
        let bit = off + k;
        if d[(bit / 8) as usize] >> (bit % 8) & 1 != 0 {
            v |= 1 << k;
        }
    }
    if signed_v && bits < 32 && v & (1 << (bits - 1)) != 0 {
        v |= !0u64 << bits;
    }
    Some(v as i64 as i32)
}

fn pointer_report(i: usize, d: &[u8]) {
    let layouts: &Vec<Layout> = unsafe { &*(&raw const LAYOUTS) };
    let Some(l) = layouts.get(i) else { return };
    if let Some(id) = l.id {
        if d.first() != Some(&id) {
            return;
        }
    }
    let get = |a: &Axis| extract(d, a.off, a.bits, a.min < 0);
    let (Some(x), Some(y)) = (get(&l.x), get(&l.y)) else { return };
    let wheel = l.wheel.as_ref().and_then(|a| get(a)).map(|w| -w).unwrap_or(0);
    let mut buttons = 0u8;
    for k in 0..l.btn_count.min(3) {
        if extract(d, l.btn_off + k, 1, false) == Some(1) {
            buttons |= 1 << k;
        }
    }
    if l.absolute {
        let norm = |v: i32, a: &Axis| -> i32 {
            let span = (a.max as i64 - a.min as i64).max(1);
            (((v as i64 - a.min as i64) * 32767) / span).clamp(0, 32767) as i32
        };
        mouse::inject_abs(norm(x, &l.x), norm(y, &l.y), wheel, buttons);
    } else {
        mouse::inject(x, y, wheel, buttons);
    }
}
