use super::super::{keyboard, mouse, pit};
use alloc::vec::Vec;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Keyboard,
    Mouse,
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

