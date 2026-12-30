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

fn encode_key(k: Key) -> i32 {
    match k {
        Key::Char(c) => c as i32,
        Key::Enter => 0x11_0001,
        Key::Backspace => 0x11_0002,
        Key::Tab => 0x11_0003,
        Key::Esc => 0x11_0004,
        Key::Up => 0x11_0005,
        Key::Down => 0x11_0006,
        Key::Left => 0x11_0007,
        Key::Right => 0x11_0008,
        Key::Home => 0x11_0009,
        Key::End => 0x11_000A,
        Key::PageUp => 0x11_000B,
        Key::PageDown => 0x11_000C,
        Key::Delete => 0x11_000D,
        Key::Super => 0x11_000E,
        Key::F(n) => 0x11_0100 + n as i32,
    }
}

fn color(c: u32) -> u32 {
    if c >> 24 == 0xFE {
        match c & 0xFF {
            0 => col::fg(),
            1 => col::dim(),
            2 => col::win(),
            3 => col::win_alt(),
            4 => col::accent(),
            5 => col::danger(),
            6 => col::good(),
            7 => col::faint(),
            8 => col::raised(),
            9 => col::on_accent(),
            10 => col::panel(),
            11 => col::inv(),
            12 => col::titlebar(),
            _ => col::fg(),
        }
    } else {
        c & 0x00FF_FFFF
    }
}

struct Reader<'a> {
    d: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn i32(&mut self) -> Option<i32> {
        let b = self.d.get(self.at..self.at + 4)?;
        self.at += 4;
        Some(i32::from_le_bytes(b.try_into().ok()?))
    }
    fn u8(&mut self) -> Option<u8> {
        let b = *self.d.get(self.at)?;
        self.at += 1;
        Some(b)
    }
}

fn run_ops(c: &Canvas, ops: &[u8]) {
    let mut r = Reader { d: ops, at: 0 };
    let mut cur = *c;
    let (ox, oy) = (0, 0);
    while let Some(op) = r.u8() {
        macro_rules! args {
            ($($n:ident),*) => { $( let Some($n) = r.i32() else { return }; )* };
        }
        match op {
            1 => {
                args!(a);
                cur.fill(color(a as u32));
            }
            2 => {
                args!(x, y, w, h, cc);
                cur.fill_rect(x - ox, y - oy, w, h, color(cc as u32));
            }
            3 => {
                args!(x, y, w, h, rr, cc, a);
                cur.fill_round(x - ox, y - oy, w, h, rr, color(cc as u32), a as u32);
            }
            4 => {
                args!(x, y, w, h, rr, cc, a);
                cur.ring_round(x - ox, y - oy, w, h, rr, color(cc as u32), a as u32);
            }
            5 => {
                args!(x, y, rr, cc, a);
                cur.circle(x - ox, y - oy, rr, color(cc as u32), a as u32);
            }
            6 => {
                args!(x, y, cc, a);
                cur.pixel_a(x - ox, y - oy, color(cc as u32), a as u32);
            }
            7 => {
                args!(x, y, cc, face, size, len);
                let len = len.max(0) as usize;
                let Some(bytes) = r.d.get(r.at..r.at + len) else { return };
                r.at += len;
                let s = String::from_utf8_lossy(bytes);
                let f = match face {
                    1 => font::Face::Bold,
                    2 => font::Face::Mono,
                    _ => font::Face::Sans,
                };
                font::draw(&cur, x - ox, y - oy, &s, f, size.clamp(6, 96) as u16, color(cc as u32), 255);
            }
            8 => {
                args!(x0, y0, x1, y1, cc, a);
                cur.line(x0 - ox, y0 - oy, x1 - ox, y1 - oy, color(cc as u32), a as u32);
            }
            9 => {
                args!(x, y, w, h, cc, a);
                cur.blend_rect(x - ox, y - oy, w, h, color(cc as u32), a as u32);
            }
            10 => {
                args!(x, y, w, h, cc, a);
                cur.rect_outline(x - ox, y - oy, w, h, color(cc as u32), a as u32);
            }
            11 => {
                args!(x, y, h, cc, a);
                cur.vline(x - ox, y - oy, h, color(cc as u32), a as u32);
            }
            12 => {
                args!(x0, y0, x1, y1, t, cc);
                cur.thick_line(x0 - ox, y0 - oy, x1 - ox, y1 - oy, t, color(cc as u32));
            }
            13 => {
                args!(x, y, w, h);
                cur = if w < 0 { *c } else { c.clipped(x, y, w, h) };
            }
            _ => return,
        }
    }
}

impl App for Remote {
    fn title(&self) -> String {
        self.gui.borrow().title.clone()
    }

    fn min_size(&self) -> (i32, i32) {
        self.min
    }

    fn draw(&mut self, c: &Canvas, focused: bool) {
        if self.size != (c.w, c.h) {
            self.size = (c.w, c.h);
            let mut g = self.gui.borrow_mut();
            g.w = c.w;
            g.h = c.h;
            g.push([gui::EV_RESIZE, c.w, c.h, 0, 0]);
        }
        if self.focused != focused {
            self.focused = focused;
            self.gui.borrow_mut().push([gui::EV_FOCUS, focused as i32, 0, 0, 0]);
        }
        c.fill(col::win());
        if let Some(e) = &self.fallback {
            c.text(16, 16, e, col::danger());
            return;
        }
        let ops: Vec<u8> = self.gui.borrow().ops.clone();
        self.seen = self.gui.borrow().frame;
        run_ops(c, &ops);
    }

    fn key(&mut self, e: KeyEvent) {
        let m = e.ctrl as i32 | (e.alt as i32) << 1 | (e.shift as i32) << 2 | (e.meta as i32) << 3;
        self.gui.borrow_mut().push([gui::EV_KEY, encode_key(e.key), m, 0, 0]);
    }

    fn mouse(&mut self, e: MouseEv) {
        let (kind, delta) = match e.kind {
            MouseKind::Down(1) => (0, 0),
            MouseKind::Down(2) => (1, 0),
            MouseKind::Down(_) => (2, 0),
            MouseKind::Up => (3, 0),
            MouseKind::Move => (4, 0),
            MouseKind::Wheel(d) => (5, d),
        };
        self.gui.borrow_mut().push([gui::EV_MOUSE, e.x, e.y, kind, delta]);
    }

    fn tick(&mut self, _now: u64) -> bool {
        self.gui.borrow().frame != self.seen
    }

    fn wants_close(&self) -> bool {
        if self.fallback.is_some() {
            return false;
        }
        !matches!(proc::exit_code(self.pid), Some(None))
    }
}

impl Drop for Remote {
    fn drop(&mut self) {
        if self.pid != 0 {
            self.gui.borrow_mut().push([gui::EV_CLOSE, 0, 0, 0, 0]);
            proc::kill_later(self.pid, 1500);
        }
    }
}
