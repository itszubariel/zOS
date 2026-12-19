use crate::drivers::keyboard::{Key, KeyEvent};
use crate::fs;
use crate::gfx::{font, Canvas};
use crate::gui::app::{App, MouseEv, MouseKind};
use crate::gui::col;
use crate::gui::widgets::{button, hit};
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

const TOOL_H: i32 = 44;
const STATUS_H: i32 = 28;
const GUTTER: i32 = 52;

pub struct Notes {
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
}

impl Notes {
    pub fn new(path: Option<String>) -> Notes {
        let mut n = Notes {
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
        };
        if let Some(p) = path {
            n.load(&p);
        }
        n
    }

    fn load(&mut self, p: &str) {
        match fs::fs().read(p) {
            Some(d) => {
                self.lines = d.split(|&b| b == b'\n').map(|l| l.to_vec()).collect();
                if self.lines.len() > 1 && self.lines.last().map(|l| l.is_empty()).unwrap_or(false) {
                    self.lines.pop();
                }
                if self.lines.is_empty() {
                    self.lines.push(Vec::new());
                }
                self.path = Some(p.to_string());
                self.status = alloc::format!("Opened {}", fs::basename(p));
            }
            None => {
                self.path = Some(p.to_string());
                self.status = String::from("New file");
            }
        }
    }

    fn save(&mut self) {
        let path = match &self.path {
            Some(p) => p.clone(),
            None => {
                let n = fs::fs().unique_name("/home/guest", "untitled", ".txt");
                alloc::format!("/home/guest/{}", n)
            }
        };
        let mut data = Vec::new();
        for (i, l) in self.lines.iter().enumerate() {
            data.extend_from_slice(l);
            if i + 1 < self.lines.len() {
                data.push(b'\n');
            }
        }
        data.push(b'\n');
        match fs::fs().write(&path, &data) {
            Ok(()) => {
                self.status = alloc::format!("Saved {} ({} bytes)", fs::basename(&path), data.len());
                self.path = Some(path);
                self.modified = false;
            }
            Err(e) => self.status = alloc::format!("Save failed: {}", e),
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
}

impl App for Notes {
    fn title(&self) -> String {
        let name = self.path.as_deref().map(fs::basename).unwrap_or("Untitled");
        alloc::format!("{}{}", name, if self.modified { " *" } else { "" })
    }
    fn min_size(&self) -> (i32, i32) {
        (380, 240)
    }
    fn tick(&mut self, now: u64) -> bool {
        if now - self.last_blink > 530 {
            self.last_blink = now;
            self.blink = !self.blink;
            return true;
        }
        false
    }

    fn mouse(&mut self, e: MouseEv) {
        self.mx = e.x;
        self.my = e.y;
        match e.kind {
            MouseKind::Down(1) => {
                if hit(e.x, e.y, 12, 8, 68, 28) {
                    self.save();
                } else if hit(e.x, e.y, 88, 8, 68, 28) {
                    *self = Notes::new(None);
                } else if e.y >= TOOL_H {
                    let row = ((e.y - TOOL_H - 6) / font::CH).max(0) as usize + self.top;
                    self.cy = row.min(self.lines.len() - 1);
                    let colm = ((e.x - GUTTER - 10 + font::CW / 2) / font::CW).max(0) as usize + self.left;
                    self.cx = colm.min(self.lines[self.cy].len());
                    self.clamp();
                }
            }
            MouseKind::Wheel(d) => {
                let max = self.lines.len().saturating_sub(1);
                self.top = (self.top as i32 - d * 3).clamp(0, max as i32) as usize;
            }
            _ => {}
        }
    }

    fn key(&mut self, e: KeyEvent) {
        self.blink = true;
        let (cx, cy) = (self.cx, self.cy);
        match e.key {
            Key::Char('s') if e.ctrl => return self.save(),
            Key::Char('n') if e.ctrl => {
                *self = Notes::new(None);
                return;
            }
            Key::Char(c) if !e.ctrl && c.is_ascii() => {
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
                if cx > 0 { self.cx -= 1 } else if cy > 0 { self.cy -= 1; self.cx = self.lines[self.cy].len(); }
            }
            Key::Right => {
                if cx < self.lines[cy].len() { self.cx += 1 } else if cy + 1 < self.lines.len() { self.cy += 1; self.cx = 0; }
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

    fn draw(&mut self, c: &Canvas, focused: bool) {
        let body_h = c.h - TOOL_H - STATUS_H;
        self.rows = (((body_h - 12) / font::CH) as usize).max(1);
        self.cols = (((c.w - GUTTER - 20) / font::CW) as usize).max(1);
        c.fill(col::win());
        c.fill_rect(0, 0, c.w, TOOL_H, col::panel());
        c.hspan(0, TOOL_H - 1, c.w, col::fg(), 24);
        button(c, 12, 8, 68, 28, "Save", hit(self.mx, self.my, 12, 8, 68, 28), true);
        button(c, 88, 8, 68, 28, "New", hit(self.mx, self.my, 88, 8, 68, 28), false);
        let name = self.path.as_deref().unwrap_or("unsaved");
        let nw = crate::gfx::text_width(name);
        if c.w - nw - 16 > 180 {
            c.text_center_y(c.w - nw - 16, 0, TOOL_H, name, col::dim());
        }

        c.fill_rect(0, TOOL_H, GUTTER, body_h, col::win_alt());
        c.vline(GUTTER - 1, TOOL_H, body_h, col::fg(), 18);
        let text_area = c.clipped(GUTTER, TOOL_H, c.w - GUTTER, body_h);
        for r in 0..self.rows {
            let li = self.top + r;
            if li >= self.lines.len() {
                break;
            }
            let y = TOOL_H + 6 + r as i32 * font::CH;
            if li == self.cy {
                c.blend_rect(GUTTER, y, c.w - GUTTER, font::CH, col::accent(), 26);
            }
            let num = alloc::format!("{:>3}", li + 1);
            c.text_mono(12, y, &num, if li == self.cy { col::accent() } else { col::faint() });
            let line = &self.lines[li];
            let start = self.left.min(line.len());
            let end = (start + self.cols + 1).min(line.len());
            if let Ok(s) = core::str::from_utf8(&line[start..end]) {
                text_area.text_mono(GUTTER + 10, y, s, col::fg());
            }
        }
        if self.cy >= self.top && self.cy < self.top + self.rows && self.cx >= self.left {
            let x = GUTTER + 10 + (self.cx - self.left) as i32 * font::CW;
            let y = TOOL_H + 6 + (self.cy - self.top) as i32 * font::CH;
            if focused && self.blink {
                c.fill_rect(x, y + 1, 2, font::CH - 2, col::accent());
            } else if !focused {
                c.fill_rect(x, y + 1, 2, font::CH - 2, col::dim());
            }
        }
        crate::gui::widgets::scrollbar(c, c.w - 9, TOOL_H + 6, body_h - 12, self.lines.len() as i32, self.rows as i32, self.top as i32);
        let sy = c.h - STATUS_H;
        c.fill_rect(0, sy, c.w, STATUS_H, col::panel());
        c.hspan(0, sy, c.w, col::fg(), 24);
        c.text_center_y(14, sy, STATUS_H, &self.status, col::dim());
        let pos = alloc::format!("Ln {}, Col {}", self.cy + 1, self.cx + 1);
        c.text_center_y(c.w - crate::gfx::text_width(&pos) - 14, sy, STATUS_H, &pos, col::fg());
    }
}
