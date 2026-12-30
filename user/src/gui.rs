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

