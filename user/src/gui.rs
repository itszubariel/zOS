use crate::{syscall, GUI_EVENT, GUI_INFO, GUI_PRESENT, GUI_TEXTW, GUI_TITLE};
use alloc::vec::Vec;

pub const THEME: u32 = 0xFE00_0000;
pub const FG: u32 = THEME;
pub const DIM: u32 = THEME | 1;
pub const WIN: u32 = THEME | 2;
pub const WIN_ALT: u32 = THEME | 3;
pub const ACCENT: u32 = THEME | 4;
pub const DANGER: u32 = THEME | 5;
pub const GOOD: u32 = THEME | 6;
pub const FAINT: u32 = THEME | 7;
pub const RAISED: u32 = THEME | 8;
pub const ON_ACCENT: u32 = THEME | 9;
pub const PANEL: u32 = THEME | 10;
pub const INV: u32 = THEME | 11;
pub const TITLEBAR: u32 = THEME | 12;

pub const SANS: u8 = 0;
pub const BOLD: u8 = 1;
pub const MONO: u8 = 2;
pub const UI: u16 = 14;
pub const SMALL: u16 = 12;
pub const MONO_SIZE: u16 = 15;

pub const fn rgb(r: u8, g: u8, b: u8) -> u32 {
    ((r as u32) << 16) | ((g as u32) << 8) | b as u32
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Key {
    Char(char),
    Enter,
    Backspace,
    Tab,
    Esc,
    Up,
    Down,
    Left,
    Right,
    Home,
    End,
    PageUp,
    PageDown,
    Delete,
    F(u8),
    Super,
}

#[derive(Clone, Copy, Debug)]
pub struct Mods {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub meta: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Button {
    Left,
    Right,
    Other,
}

#[derive(Clone, Copy, Debug)]
pub enum Event {
    Key(Key, Mods),
    Down(i32, i32, Button),
    Up(i32, i32),
    Move(i32, i32),
    Wheel(i32, i32, i32),
    Resize(i32, i32),
    Focus(bool),
    Close,
}

fn decode_key(code: u32) -> Option<Key> {
    if code < 0x11_0000 {
        return char::from_u32(code).map(Key::Char);
    }
    Some(match code - 0x11_0000 {
        1 => Key::Enter,
        2 => Key::Backspace,
        3 => Key::Tab,
        4 => Key::Esc,
        5 => Key::Up,
        6 => Key::Down,
        7 => Key::Left,
        8 => Key::Right,
        9 => Key::Home,
        10 => Key::End,
        11 => Key::PageUp,
        12 => Key::PageDown,
        13 => Key::Delete,
        14 => Key::Super,
        n if (0x100..0x200).contains(&n) => Key::F((n - 0x100) as u8),
        _ => return None,
    })
}

pub struct Window {
    pub w: i32,
    pub h: i32,
    ops: Vec<u8>,
}

fn text_width_face(s: &str, size: u16, face: u8) -> i32 {
    syscall(GUI_TEXTW, s.as_ptr() as u64, s.len() as u64, size as u64, face as u64) as i32
}

pub fn text_width(s: &str) -> i32 {
    text_width_face(s, UI, SANS)
}

pub fn text_width_sz(s: &str, size: u16, bold: bool) -> i32 {
    text_width_face(s, size, if bold { BOLD } else { SANS })
}

pub fn text_width_mono(s: &str) -> i32 {
    text_width_face(s, MONO_SIZE, MONO)
}

impl Window {
    pub fn open() -> Option<Window> {
        let mut b = [0u8; 8];
        if syscall(GUI_INFO, b.as_mut_ptr() as u64, 0, 0, 0) < 0 {
            return None;
        }
        Some(Window {
            w: i32::from_le_bytes(b[..4].try_into().unwrap()),
            h: i32::from_le_bytes(b[4..].try_into().unwrap()),
            ops: Vec::new(),
        })
    }

    pub fn set_title(&self, t: &str) {
        syscall(GUI_TITLE, t.as_ptr() as u64, t.len() as u64, 0, 0);
    }

    pub fn poll(&mut self) -> Option<Event> {
        let mut b = [0u8; 20];
        if syscall(GUI_EVENT, b.as_mut_ptr() as u64, 0, 0, 0) != 1 {
            return None;
        }
        let v = |i: usize| i32::from_le_bytes(b[i * 4..i * 4 + 4].try_into().unwrap());
        match v(0) {
            1 => {
                let m = v(2);
                Some(Event::Key(
                    decode_key(v(1) as u32)?,
                    Mods { ctrl: m & 1 != 0, alt: m & 2 != 0, shift: m & 4 != 0, meta: m & 8 != 0 },
                ))
            }
            2 => Some(match v(3) {
                0 => Event::Down(v(1), v(2), Button::Left),
                1 => Event::Down(v(1), v(2), Button::Right),
                2 => Event::Down(v(1), v(2), Button::Other),
                3 => Event::Up(v(1), v(2)),
                4 => Event::Move(v(1), v(2)),
                _ => Event::Wheel(v(1), v(2), v(4)),
            }),
            3 => {
                self.w = v(1);
                self.h = v(2);
                Some(Event::Resize(v(1), v(2)))
            }
            4 => Some(Event::Close),
            5 => Some(Event::Focus(v(1) != 0)),
            _ => None,
        }
    }

    pub fn present(&mut self) {
        syscall(GUI_PRESENT, self.ops.as_ptr() as u64, self.ops.len() as u64, 0, 0);
        self.ops.clear();
    }

    fn op(&mut self, code: u8, args: &[i32]) {
        self.ops.push(code);
        for a in args {
            self.ops.extend_from_slice(&a.to_le_bytes());
        }
    }

    pub fn clear(&mut self, c: u32) {
        self.op(1, &[c as i32]);
    }
    pub fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        self.op(2, &[x, y, w, h, c as i32]);
    }
    pub fn fill_round(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, c: u32, a: u32) {
        self.op(3, &[x, y, w, h, r, c as i32, a as i32]);
    }
    pub fn ring_round(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, c: u32, a: u32) {
        self.op(4, &[x, y, w, h, r, c as i32, a as i32]);
    }
    pub fn circle(&mut self, cx: i32, cy: i32, r: i32, c: u32, a: u32) {
        self.op(5, &[cx, cy, r, c as i32, a as i32]);
    }
    pub fn pixel_a(&mut self, x: i32, y: i32, c: u32, a: u32) {
        self.op(6, &[x, y, c as i32, a as i32]);
    }
    pub fn text_face(&mut self, x: i32, y: i32, s: &str, c: u32, face: u8, size: u16) {
        self.op(7, &[x, y, c as i32, face as i32, size as i32, s.len() as i32]);
        self.ops.extend_from_slice(s.as_bytes());
    }
    pub fn text(&mut self, x: i32, y: i32, s: &str, c: u32) {
        self.text_face(x, y, s, c, SANS, UI);
    }
    pub fn text_bold(&mut self, x: i32, y: i32, s: &str, c: u32) {
        self.text_face(x, y, s, c, BOLD, UI);
    }
    pub fn text_small(&mut self, x: i32, y: i32, s: &str, c: u32) {
        self.text_face(x, y, s, c, SANS, SMALL);
    }
    pub fn text_sz(&mut self, x: i32, y: i32, s: &str, c: u32, size: u16, bold: bool) {
        self.text_face(x, y, s, c, if bold { BOLD } else { SANS }, size);
    }
    pub fn text_mono(&mut self, x: i32, y: i32, s: &str, c: u32) {
        self.text_face(x, y, s, c, MONO, MONO_SIZE);
    }
    pub fn text_center_y(&mut self, x: i32, y: i32, h: i32, s: &str, c: u32) {
        self.text_face(x, y + (h - 18) / 2, s, c, SANS, UI);
    }
    pub fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: u32, a: u32) {
        self.op(8, &[x0, y0, x1, y1, c as i32, a as i32]);
    }
    pub fn blend_rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32, a: u32) {
        self.op(9, &[x, y, w, h, c as i32, a as i32]);
    }
    pub fn rect_outline(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32, a: u32) {
        self.op(10, &[x, y, w, h, c as i32, a as i32]);
    }
    pub fn vline(&mut self, x: i32, y: i32, h: i32, c: u32, a: u32) {
        self.op(11, &[x, y, h, c as i32, a as i32]);
    }
    pub fn thick_line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, t: i32, c: u32) {
        self.op(12, &[x0, y0, x1, y1, t, c as i32]);
    }
    pub fn clip(&mut self, x: i32, y: i32, w: i32, h: i32) {
        self.op(13, &[x, y, w, h]);
    }
    pub fn unclip(&mut self) {
        self.op(13, &[0, 0, -1, -1]);
    }
}
