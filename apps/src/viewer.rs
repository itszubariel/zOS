use gfx::{self, font, Canvas};
use kernel::drivers::keyboard::{Key, KeyEvent};
use wm::app::{App, MouseEv, MouseKind};
use wm::{col, widgets};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

const STATUS_H: i32 = 24;

pub struct Viewer {
    path: String,
    data: Vec<u8>,
    starts: Vec<usize>,
    top: usize,
    left: usize,
    input: String,
    note: String,
    view_h: i32,
    view_w: i32,
}

impl Viewer {
    pub fn new(arg: Option<String>) -> Viewer {
        let mut v = Viewer { path: String::new(), data: Vec::new(), starts: Vec::new(), top: 0, left: 0, input: String::new(), note: String::new(), view_h: 300, view_w: 600 };
        if let Some(p) = arg {
            v.load(&p);
        }
        v
    }

    fn load(&mut self, path: &str) {
        let p = kernel::fs::resolve("/", path);
        match kernel::fs::fs().read(&p) {
            Some(d) => {
                self.data = d.clone();
                self.starts.clear();
                self.starts.push(0);
                for (i, b) in self.data.iter().enumerate() {
                    if *b == b'\n' && i + 1 < self.data.len() {
                        self.starts.push(i + 1);
                    }
                }
                self.path = p;
                self.top = 0;
                self.left = 0;
                self.note.clear();
            }
            None => self.note = format!("no such file: {}", p),
        }
    }

    fn lines(&self) -> usize {
        self.starts.len()
    }
    fn rows(&self) -> usize {
        ((self.view_h / font::CH).max(1)) as usize
    }
    fn clamp(&mut self) {
        let max = self.lines().saturating_sub(self.rows());
        self.top = self.top.min(max);
    }
    fn line(&self, i: usize) -> String {
        let st = self.starts[i];
        let en = if i + 1 < self.starts.len() { self.starts[i + 1] } else { self.data.len() };
        let raw = String::from_utf8_lossy(&self.data[st..en]);
        let mut out = String::new();
        for ch in raw.chars() {
            match ch {
                '\n' | '\r' => {}
                '\t' => out.push_str("    "),
                c if (c as u32) < 32 || (c as u32) > 126 => out.push('?'),
                c => out.push(c),
            }
        }
        out
    }
}

impl App for Viewer {
    fn title(&self) -> String {
        if self.path.is_empty() { String::from("Viewer") } else { format!("{} - Viewer", self.path.rsplit('/').next().unwrap_or(&self.path)) }
    }
    fn min_size(&self) -> (i32, i32) {
        (420, 260)
    }
    fn key(&mut self, e: KeyEvent) {
        if self.path.is_empty() {
            match e.key {
                Key::Enter => {
                    let p = String::from(self.input.trim());
                    if !p.is_empty() {
                        self.load(&p);
                    }
                }
                Key::Backspace => {
                    self.input.pop();
                }
                Key::Char(c) if !e.ctrl && !e.alt => self.input.push(c),
                _ => {}
            }
            return;
        }
        let page = self.rows().saturating_sub(1).max(1);
        match e.key {
            Key::Up => self.top = self.top.saturating_sub(1),
            Key::Down => self.top += 1,
            Key::PageUp => self.top = self.top.saturating_sub(page),
            Key::PageDown | Key::Char(' ') => self.top += page,
            Key::Home => self.top = 0,
            Key::End => self.top = usize::MAX / 2,
            Key::Left => self.left = self.left.saturating_sub(8),
            Key::Right => self.left += 8,
            Key::Char('o') if e.ctrl => {
                self.path.clear();
                self.input.clear();
            }
            _ => {}
        }
        self.clamp();
    }
    fn mouse(&mut self, e: MouseEv) {
        if let MouseKind::Wheel(d) = e.kind {
            if d < 0 {
                self.top += (-d) as usize * 3;
            } else {
                self.top = self.top.saturating_sub(d as usize * 3);
            }
            self.clamp();
        }
    }
    fn draw(&mut self, c: &Canvas, _focused: bool) {
        c.fill(col::win());
        if self.path.is_empty() {
            c.text_sz(24, 24, "Open a file", col::fg(), 18, true);
            c.text(24, 62, "Type a path and press Enter", col::dim());
            let (x, y, w, h) = (24, 94, c.w - 48, 36);
            c.fill_round(x, y, w, h, 8, col::raised(), 255);
            c.ring_round(x, y, w, h, 8, col::accent(), 190);
            let tw = c.text_center_y(x + 12, y, h, &self.input, col::fg());
            c.fill_rect(x + 12 + tw + 1, y + 9, 2, h - 18, col::accent());
            if !self.note.is_empty() {
                c.text(24, 146, &self.note, col::danger());
            }
            return;
        }
        self.view_h = c.h - STATUS_H;
        self.view_w = c.w;
        self.clamp();
        let gutter = (format!("{}", self.lines()).len() as i32 + 1) * font::CW + 14;
        c.fill_rect(0, 0, gutter - 6, c.h - STATUS_H, col::win_alt());
        let page = c.clipped(0, 0, c.w, c.h - STATUS_H);
        let cols = ((c.w - gutter - 14) / font::CW).max(1) as usize;
        for r in 0..self.rows() {
            let i = self.top + r;
            if i >= self.lines() {
                break;
            }
            let y = r as i32 * font::CH + 2;
            let n = format!("{}", i + 1);
            page.text_mono(gutter - 14 - n.len() as i32 * font::CW, y, &n, col::faint());
            let line = self.line(i);
            let shown: String = line.chars().skip(self.left).take(cols).collect();
            page.text_mono(gutter, y, &shown, col::fg());
        }
        widgets::scrollbar(c, c.w - 9, 6, c.h - STATUS_H - 12, self.lines() as i32, self.rows() as i32, self.top as i32);
        let sy = c.h - STATUS_H;
        c.fill_rect(0, sy, c.w, STATUS_H, col::panel());
        c.hspan(0, sy, c.w, col::fg(), 24);
        let last = (self.top + self.rows()).min(self.lines());
        let pct = if self.lines() == 0 { 100 } else { last * 100 / self.lines() };
        let st = format!("{}   {} lines   {} KiB   lines {}-{}   {}%", self.path, self.lines(), self.data.len().div_ceil(1024), self.top + 1, last, pct);
        c.text_sz(12, sy + 5, &st, col::dim(), 12, false);
    }
}
