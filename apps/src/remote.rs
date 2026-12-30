use alloc::string::String;
use alloc::vec::Vec;
use gfx::{font, Canvas};
use kernel::drivers::keyboard::{Key, KeyEvent};
use kernel::proc::{self, gui};
use wm::app::{App, MouseEv, MouseKind};
use wm::col;

pub struct Remote {
    pid: u32,
    gui: gui::GuiRef,
    seen: u32,
    size: (i32, i32),
    focused: bool,
    fallback: Option<String>,
    min: (i32, i32),
}

pub fn install() {
    gui::set_text_width(|s, size, face| {
        let f = match face {
            1 => font::Face::Bold,
            2 => font::Face::Mono,
            _ => font::Face::Sans,
        };
        font::width(f, size, s)
    });
}

