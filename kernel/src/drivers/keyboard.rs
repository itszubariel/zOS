use crate::arch::inb;
use crate::util::Ring;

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

#[derive(Clone, Copy)]
pub struct KeyEvent {
    pub key: Key,
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub meta: bool,
}

static QUEUE: Ring<KeyEvent, 128> = Ring::new();

static LOWER: &[u8; 58] = b"\0\x1b1234567890-=\x08\tqwertyuiop[]\n\0asdfghjkl;'`\0\\zxcvbnm,./\0*\0 ";
static UPPER: &[u8; 58] = b"\0\x1b!@#$%^&*()_+\x08\tQWERTYUIOP{}\n\0ASDFGHJKL:\"~\0|ZXCVBNM<>?\0*\0 ";

static mut SHIFT: bool = false;
static mut CTRL: bool = false;
static mut ALT: bool = false;
static mut CAPS: bool = false;
static mut EXT: bool = false;
static mut META: bool = false;
static mut META_USED: bool = false;

pub fn on_irq() {
    while inb(0x64) != 0xFF && inb(0x64) & 0x21 == 0x01 {
        feed(inb(0x60));
    }
}

pub fn inject(sc: u8) {
    feed(sc);
}

fn feed(sc: u8) {
    unsafe {
        if sc == 0xE0 {
            EXT = true;
            return;
        }
        let ext = EXT;
        EXT = false;
        let release = sc & 0x80 != 0;
        let code = sc & 0x7f;

        match (code, ext) {
            (0x2a, false) | (0x36, false) => { SHIFT = !release; return; }
            (0x1d, _) => { CTRL = !release; return; }
            (0x38, _) => { ALT = !release; return; }
            (0x5b, true) | (0x5c, true) => {
                if !release {
                    META = true;
                    META_USED = false;
                } else {
                    META = false;
                    if !META_USED {
                        QUEUE.push(KeyEvent { key: Key::Super, ctrl: CTRL, alt: ALT, shift: SHIFT, meta: false });
                    }
                }
                return;
            }
            (0x3a, false) => { if !release { CAPS = !CAPS; } return; }
            _ => {}
        }
        if release {
            return;
        }

        let key = if ext {
            match code {
                0x48 => Key::Up,
                0x50 => Key::Down,
                0x4b => Key::Left,
                0x4d => Key::Right,
                0x47 => Key::Home,
                0x4f => Key::End,
                0x49 => Key::PageUp,
                0x51 => Key::PageDown,
                0x53 => Key::Delete,
                0x1c => Key::Enter,
                _ => return,
            }
        } else if (0x3b..=0x44).contains(&code) {
            Key::F(code - 0x3b + 1)
        } else if code == 0x57 {
            Key::F(11)
        } else if code == 0x58 {
            Key::F(12)
        } else if (code as usize) < LOWER.len() {
            let mut c = if SHIFT { UPPER[code as usize] } else { LOWER[code as usize] };
            if CAPS && c.is_ascii_alphabetic() {
                c = if SHIFT { c.to_ascii_lowercase() } else { c.to_ascii_uppercase() };
            }
            match c {
                0 => return,
                b'\n' => Key::Enter,
                0x08 => Key::Backspace,
                b'\t' => Key::Tab,
                0x1b => Key::Esc,
                c => Key::Char(c as char),
            }
        } else {
            return;
        };
        if META {
            META_USED = true;
        }
        QUEUE.push(KeyEvent { key, ctrl: CTRL, alt: ALT, shift: SHIFT, meta: META });
    }
}

pub fn pop() -> Option<KeyEvent> {
    QUEUE.pop()
}
