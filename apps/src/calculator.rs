use gfx::{self, Canvas};
use kernel::drivers::keyboard::{Key, KeyEvent};
use wm::app::{App, MouseEv, MouseKind};
use wm::{col, widgets};
use alloc::format;
use alloc::string::{String, ToString};

const KEYS: [[&str; 4]; 5] = [["C", "(", ")", "<"], ["7", "8", "9", "/"], ["4", "5", "6", "*"], ["1", "2", "3", "-"], ["0", ".", "=", "+"]];
const PAD: i32 = 12;
const GAP: i32 = 8;
const DISPLAY_H: i32 = 96;

struct Parser<'a> {
    s: &'a [u8],
    i: usize,
}

impl Parser<'_> {
    fn peek(&self) -> Option<u8> {
        self.s.get(self.i).copied()
    }
    fn expr(&mut self) -> Option<f64> {
        let mut v = self.term()?;
        while let Some(c) = self.peek() {
            match c {
                b'+' => {
                    self.i += 1;
                    v += self.term()?;
                }
                b'-' => {
                    self.i += 1;
                    v -= self.term()?;
                }
                _ => break,
            }
        }
        Some(v)
    }
    fn term(&mut self) -> Option<f64> {
        let mut v = self.unary()?;
        while let Some(c) = self.peek() {
            match c {
                b'*' => {
                    self.i += 1;
                    v *= self.unary()?;
                }
                b'/' => {
                    self.i += 1;
                    let d = self.unary()?;
                    if d == 0.0 {
                        return None;
                    }
                    v /= d;
                }
                _ => break,
            }
        }
        Some(v)
    }
    fn unary(&mut self) -> Option<f64> {
        match self.peek()? {
            b'-' => {
                self.i += 1;
                Some(-self.unary()?)
            }
            b'+' => {
                self.i += 1;
                self.unary()
            }
            b'(' => {
                self.i += 1;
                let v = self.expr()?;
                if self.peek()? != b')' {
                    return None;
                }
                self.i += 1;
                Some(v)
            }
            b'0'..=b'9' | b'.' => {
                let st = self.i;
                while matches!(self.peek(), Some(b'0'..=b'9' | b'.')) {
                    self.i += 1;
                }
                core::str::from_utf8(&self.s[st..self.i]).ok()?.parse().ok()
            }
            _ => None,
        }
    }
}

pub fn eval(s: &str) -> Option<f64> {
    let mut p = Parser { s: s.as_bytes(), i: 0 };
    let v = p.expr()?;
    if p.i == s.len() && v.is_finite() { Some(v) } else { None }
}

pub fn show(v: f64) -> String {
    if v == (v as i64) as f64 && v < 1e15 && v > -1e15 {
        return format!("{}", v as i64);
    }
    let s = format!("{:.10}", v);
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

pub struct Calculator {
    expr: String,
    note: String,
    fresh: bool,
    hover: Option<(usize, usize)>,
    w: i32,
    h: i32,
}

impl Calculator {
    pub fn new() -> Calculator {
        Calculator { expr: String::new(), note: String::new(), fresh: false, hover: None, w: 300, h: 440 }
    }

    fn press(&mut self, k: &str) {
        match k {
            "C" => {
                self.expr.clear();
                self.note.clear();
                self.fresh = false;
            }
            "<" => {
                self.expr.pop();
                self.fresh = false;
            }
            "=" => {
                if self.expr.is_empty() {
                    return;
                }
                match eval(&self.expr) {
                    Some(v) => {
                        self.note = format!("{} =", self.expr);
                        self.expr = show(v);
                        self.fresh = true;
                    }
                    None => self.note = String::from("Error"),
                }
            }
            _ => {
                let operator = matches!(k, "+" | "-" | "*" | "/");
                if self.fresh && !operator {
                    self.expr.clear();
                }
                self.fresh = false;
                if self.expr.len() < 60 {
                    self.expr.push_str(k);
                }
            }
        }
    }

    fn cell(w: i32, h: i32, r: usize, c: usize) -> (i32, i32, i32, i32) {
        let top = PAD + DISPLAY_H + PAD;
        let cw = (w - PAD * 2 - GAP * 3) / 4;
        let ch = (h - top - PAD - GAP * 4) / 5;
        (PAD + c as i32 * (cw + GAP), top + r as i32 * (ch + GAP), cw, ch)
    }

    fn at(&self, w: i32, h: i32, x: i32, y: i32) -> Option<(usize, usize)> {
        for r in 0..5 {
            for c in 0..4 {
                let (bx, by, bw, bh) = Self::cell(w, h, r, c);
                if widgets::hit(x, y, bx, by, bw, bh) {
                    return Some((r, c));
                }
            }
        }
        None
    }
}

impl App for Calculator {
    fn title(&self) -> String {
        String::from("Calculator")
    }
    fn min_size(&self) -> (i32, i32) {
        (280, 400)
    }
    fn key(&mut self, e: KeyEvent) {
        match e.key {
            Key::Enter => self.press("="),
            Key::Backspace => self.press("<"),
            Key::Esc => self.press("C"),
            Key::Char('c') if !e.ctrl && !e.alt => self.press("C"),
            Key::Char('=') => self.press("="),
            Key::Char(ch) if !e.ctrl && !e.alt && "0123456789.+-*/()".contains(ch) => {
                let mut b = [0u8; 4];
                self.press(ch.encode_utf8(&mut b));
            }
            _ => {}
        }
    }
    fn mouse(&mut self, e: MouseEv) {
        self.hover = self.at(self.w, self.h, e.x, e.y);
        if let (MouseKind::Down(1), Some((r, c))) = (e.kind, self.hover) {
            self.press(KEYS[r][c]);
        }
    }
    fn draw(&mut self, c: &Canvas, _focused: bool) {
        self.w = c.w;
        self.h = c.h;
        c.fill(col::win());
        c.fill_round(PAD, PAD, c.w - PAD * 2, DISPLAY_H, 10, col::raised(), 255);
        if !self.note.is_empty() {
            let nw = gfx::text_width_sz(&self.note, 13, false);
            c.text_sz(c.w - PAD - 12 - nw, PAD + 10, &self.note, col::dim(), 13, false);
        }
        let shown = if self.expr.is_empty() { String::from("0") } else { self.expr.clone() };
        let size = if gfx::text_width_sz(&shown, 30, false) > c.w - PAD * 2 - 24 { 20 } else { 30 };
        let tw = gfx::text_width_sz(&shown, size, false);
        c.text_sz(c.w - PAD - 12 - tw, PAD + DISPLAY_H - 12 - size as i32 - 8, &shown, if self.expr.is_empty() { col::faint() } else { col::fg() }, size, false);
        for r in 0..5 {
            for cc in 0..4 {
                let (x, y, w, h) = Self::cell(c.w, c.h, r, cc);
                let label = KEYS[r][cc];
                let op = matches!(label, "/" | "*" | "-" | "+" | "=");
                widgets::button(c, x, y, w, h, if label == "<" { "del" } else { label }, self.hover == Some((r, cc)), op);
            }
        }
    }
}
