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

