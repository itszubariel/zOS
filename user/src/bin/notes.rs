#![no_std]
#![no_main]

extern crate alloc;

use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;
use ulib::gui::{self, Button, Event, Key, Mods, Window};

const TOOL_H: i32 = 44;
const STATUS_H: i32 = 28;
const GUTTER: i32 = 52;
const CW: i32 = 9;
const CH: i32 = 19;

fn hit(px: i32, py: i32, x: i32, y: i32, w: i32, h: i32) -> bool {
    px >= x && py >= y && px < x + w && py < y + h
}

fn basename(p: &str) -> &str {
    p.rsplit('/').next().unwrap_or(p)
}

struct Notes {
    path: Option<String>,
    lines: Vec<Vec<u8>>,
    cx: usize,
    cy: usize,
    top: usize,
    left: usize,
    modified: bool,
    status: String,
    mx: i32,
    my: i32,
    rows: usize,
    cols: usize,
    blink: bool,
    last_blink: u64,
    focused: bool,
}

impl Notes {
    fn blank() -> Notes {
        Notes {
            path: None,
            lines: vec![Vec::new()],
            cx: 0,
            cy: 0,
            top: 0,
            left: 0,
            modified: false,
            status: String::from("Ctrl+S to save"),
            mx: -1,
            my: -1,
            rows: 10,
            cols: 40,
            blink: true,
            last_blink: 0,
            focused: true,
        }
    }

    fn load(&mut self, p: &str) {
        match ulib::read_file(p) {
            Some(d) => {
                self.lines = d.split(|&b| b == b'\n').map(|l| l.to_vec()).collect();
                if self.lines.len() > 1 && self.lines.last().map(|l| l.is_empty()).unwrap_or(false) {
                    self.lines.pop();
                }
                if self.lines.is_empty() {
                    self.lines.push(Vec::new());
                }
                self.path = Some(p.to_string());
                self.status = alloc::format!("Opened {}", basename(p));
            }
            None => {
                self.path = Some(p.to_string());
                self.status = String::from("New file");
            }
        }
    }

    fn unique_name() -> String {
        let first = "/home/guest/untitled.txt".to_string();
        if ulib::stat(&first).is_none() {
            return first;
        }
        for i in 2.. {
            let n = alloc::format!("/home/guest/untitled {}.txt", i);
            if ulib::stat(&n).is_none() {
                return n;
            }
        }
        first
    }

    fn save(&mut self) {
        let path = match &self.path {
            Some(p) => p.clone(),
            None => Self::unique_name(),
        };
        let mut data = Vec::new();
        for (i, l) in self.lines.iter().enumerate() {
            data.extend_from_slice(l);
            if i + 1 < self.lines.len() {
                data.push(b'\n');
            }
        }
        data.push(b'\n');
        if ulib::write_file(&path, &data, false) {
            self.status = alloc::format!("Saved {} ({} bytes)", basename(&path), data.len());
            self.path = Some(path);
            self.modified = false;
        } else {
            self.status = alloc::format!("Save failed: {}", path);
        }
    }

    fn clamp(&mut self) {
        self.cy = self.cy.min(self.lines.len() - 1);
        self.cx = self.cx.min(self.lines[self.cy].len());
        if self.cy < self.top {
            self.top = self.cy;
        }
        if self.cy >= self.top + self.rows {
            self.top = self.cy + 1 - self.rows;
        }
        if self.cx < self.left {
            self.left = self.cx;
        }
        if self.cx >= self.left + self.cols {
            self.left = self.cx + 1 - self.cols;
        }
    }

    fn title(&self) -> String {
        let name = self.path.as_deref().map(basename).unwrap_or("Untitled");
        alloc::format!("{}{}", name, if self.modified { " *" } else { "" })
    }

    fn mouse_down(&mut self, x: i32, y: i32) {
        if hit(x, y, 12, 8, 68, 28) {
            self.save();
        } else if hit(x, y, 88, 8, 68, 28) {
            *self = Notes::blank();
        } else if y >= TOOL_H {
            let row = ((y - TOOL_H - 6) / CH).max(0) as usize + self.top;
            self.cy = row.min(self.lines.len() - 1);
            let colm = ((x - GUTTER - 10 + CW / 2) / CW).max(0) as usize + self.left;
            self.cx = colm.min(self.lines[self.cy].len());
            self.clamp();
        }
    }

    fn key(&mut self, k: Key, m: Mods) {
        self.blink = true;
        let (cx, cy) = (self.cx, self.cy);
        match k {
            Key::Char('s') if m.ctrl => return self.save(),
            Key::Char('n') if m.ctrl => {
                *self = Notes::blank();
                return;
            }
            Key::Char(c) if !m.ctrl && c.is_ascii() => {
                self.lines[cy].insert(cx, c as u8);
                self.cx += 1;
                self.modified = true;
            }
            Key::Tab => {
                for _ in 0..4 {
                    self.lines[cy].insert(self.cx, b' ');
                    self.cx += 1;
                }
                self.modified = true;
            }
            Key::Enter => {
                let rest = self.lines[cy].split_off(cx);
                let indent = self.lines[cy].iter().take_while(|&&b| b == b' ').count();
                let mut nl = vec![b' '; indent];
                nl.extend(rest);
                self.lines.insert(cy + 1, nl);
                self.cy += 1;
                self.cx = indent;
                self.modified = true;
            }
            Key::Backspace => {
                if cx > 0 {
                    self.lines[cy].remove(cx - 1);
                    self.cx -= 1;
                } else if cy > 0 {
                    let l = self.lines.remove(cy);
                    self.cy -= 1;
                    self.cx = self.lines[self.cy].len();
                    self.lines[self.cy].extend(l);
                }
                self.modified = true;
            }
            Key::Delete => {
                if cx < self.lines[cy].len() {
                    self.lines[cy].remove(cx);
                } else if cy + 1 < self.lines.len() {
                    let l = self.lines.remove(cy + 1);
                    self.lines[cy].extend(l);
                }
                self.modified = true;
            }
            Key::Left => {
                if cx > 0 {
                    self.cx -= 1
                } else if cy > 0 {
                    self.cy -= 1;
                    self.cx = self.lines[self.cy].len();
                }
            }
            Key::Right => {
                if cx < self.lines[cy].len() {
                    self.cx += 1
                } else if cy + 1 < self.lines.len() {
                    self.cy += 1;
                    self.cx = 0;
                }
            }
            Key::Up => self.cy = cy.saturating_sub(1),
            Key::Down => self.cy = (cy + 1).min(self.lines.len() - 1),
            Key::Home => self.cx = 0,
            Key::End => self.cx = self.lines[cy].len(),
            Key::PageUp => self.cy = cy.saturating_sub(self.rows),
            Key::PageDown => self.cy = (cy + self.rows).min(self.lines.len() - 1),
            _ => {}
        }
        self.clamp();
    }

    fn button(&self, g: &mut Window, x: i32, y: i32, w: i32, h: i32, label: &str, primary: bool) {
        let hover = hit(self.mx, self.my, x, y, w, h);
        if primary {
            g.fill_round(x, y, w, h, 6, gui::ACCENT, 255);
            if hover {
                g.fill_round(x, y, w, h, 6, gui::rgb(255, 255, 255), 40);
            }
        } else {
            g.fill_round(x, y, w, h, 6, gui::RAISED, 255);
            if hover {
                g.fill_round(x, y, w, h, 6, gui::ACCENT, 30);
            }
            g.ring_round(x, y, w, h, 6, if hover { gui::ACCENT } else { gui::FG }, if hover { 150 } else { 30 });
        }
        let tw = gui::text_width(label);
        g.text_center_y(x + (w - tw) / 2, y, h, label, if primary { gui::ON_ACCENT } else { gui::FG });
    }

    fn draw(&mut self, g: &mut Window) {
        let (w, h) = (g.w, g.h);
        let body_h = h - TOOL_H - STATUS_H;
        self.rows = (((body_h - 12) / CH) as usize).max(1);
        self.cols = (((w - GUTTER - 20) / CW) as usize).max(1);
        self.clamp();
        g.clear(gui::WIN);
        g.fill_rect(0, 0, w, TOOL_H, gui::PANEL);
        g.blend_rect(0, TOOL_H - 1, w, 1, gui::FG, 24);
        self.button(g, 12, 8, 68, 28, "Save", true);
        self.button(g, 88, 8, 68, 28, "New", false);
        let name = self.path.clone().unwrap_or_else(|| "unsaved".to_string());
        let nw = gui::text_width(&name);
        if w - nw - 16 > 180 {
            g.text_center_y(w - nw - 16, 0, TOOL_H, &name, gui::DIM);
        }

        g.fill_rect(0, TOOL_H, GUTTER, body_h, gui::WIN_ALT);
        g.vline(GUTTER - 1, TOOL_H, body_h, gui::FG, 18);
        for r in 0..self.rows {
            let li = self.top + r;
            if li >= self.lines.len() {
                break;
            }
            let y = TOOL_H + 6 + r as i32 * CH;
            if li == self.cy {
                g.blend_rect(GUTTER, y, w - GUTTER, CH, gui::ACCENT, 26);
            }
            let num = alloc::format!("{:>3}", li + 1);
            g.text_mono(12, y, &num, if li == self.cy { gui::ACCENT } else { gui::FAINT });
            let line = &self.lines[li];
            let start = self.left.min(line.len());
            let end = (start + self.cols + 1).min(line.len());
            if let Ok(s) = core::str::from_utf8(&line[start..end]) {
                g.clip(GUTTER, TOOL_H, w - GUTTER, body_h);
                g.text_mono(GUTTER + 10, y, s, gui::FG);
                g.unclip();
            }
        }
        if self.cy >= self.top && self.cy < self.top + self.rows && self.cx >= self.left {
            let x = GUTTER + 10 + (self.cx - self.left) as i32 * CW;
            let y = TOOL_H + 6 + (self.cy - self.top) as i32 * CH;
            if self.focused && self.blink {
                g.fill_rect(x, y + 1, 2, CH - 2, gui::ACCENT);
            } else if !self.focused {
                g.fill_rect(x, y + 1, 2, CH - 2, gui::DIM);
            }
        }
        let total = self.lines.len() as i32;
        let visible = self.rows as i32;
        if total > visible {
            let sh = body_h - 12;
            let th = (sh * visible / total).max(24);
            let ty = TOOL_H + 6 + (sh - th) * self.top as i32 / (total - visible).max(1);
            g.fill_round(w - 9, ty, 5, th, 2, gui::ACCENT, 120);
        }
        let sy = h - STATUS_H;
        g.fill_rect(0, sy, w, STATUS_H, gui::PANEL);
        g.blend_rect(0, sy, w, 1, gui::FG, 24);
        g.text_center_y(14, sy, STATUS_H, &self.status, gui::DIM);
        let pos = alloc::format!("Ln {}, Col {}", self.cy + 1, self.cx + 1);
        g.text_center_y(w - gui::text_width(&pos) - 14, sy, STATUS_H, &pos, gui::FG);
    }
}

#[unsafe(no_mangle)]
pub fn main(args: &[&str]) -> i32 {
    let Some(mut g) = Window::open() else {
        ulib::println!("notes: needs a window (start it from the desktop)");
        return 1;
    };
    let mut n = Notes::blank();
    if let Some(p) = args.get(1) {
        n.load(p);
    }
    let mut last_title = String::new();
    let mut dirty = true;
    loop {
        let now = ulib::uptime_ms();
        while let Some(e) = g.poll() {
            dirty = true;
            match e {
                Event::Key(k, m) => n.key(k, m),
                Event::Down(x, y, Button::Left) => {
                    n.mx = x;
                    n.my = y;
                    n.mouse_down(x, y);
                }
                Event::Move(x, y) | Event::Up(x, y) => {
                    n.mx = x;
                    n.my = y;
                }
                Event::Wheel(x, y, d) => {
                    n.mx = x;
                    n.my = y;
                    let max = n.lines.len().saturating_sub(1);
                    n.top = (n.top as i32 - d * 3).clamp(0, max as i32) as usize;
                }
                Event::Focus(f) => n.focused = f,
                Event::Close => return 0,
                _ => {}
            }
        }
        if now - n.last_blink > 530 {
            n.last_blink = now;
            n.blink = !n.blink;
            dirty = true;
        }
        let title = n.title();
        if title != last_title {
            g.set_title(&title);
            last_title = title;
        }
        if dirty {
            n.draw(&mut g);
            g.present();
            dirty = false;
        }
        ulib::sleep_ms(10);
    }
}
