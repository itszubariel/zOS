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

impl Remote {
    pub fn launch(path: &str, args: &[String], size: (i32, i32), min: (i32, i32), title: &str) -> Remote {
        install();
        let g = gui::new(size.0, size.1, title);
        let l = proc::Launch { console: None, stdin: None, stdout: None, ppid: 0, gui: Some(g.clone()) };
        let (pid, fallback) = match proc::spawn_with(path, args, "/", l) {
            Ok(p) => (p, None),
            Err(e) => (0, Some(e)),
        };
        Remote { pid, gui: g, seen: 0, size, focused: true, fallback, min }
    }
}

