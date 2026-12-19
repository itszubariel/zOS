use super::app::AppKind;
use super::{col, PANEL_H};
use crate::drivers::keyboard::{Key, KeyEvent};
use crate::gfx::{self, icons, Canvas, Rect};
use alloc::string::String;
use alloc::vec::Vec;

pub const W: i32 = 360;
pub const H: i32 = 534;

pub enum Act {
    Open(AppKind),
    Restart,
    Shutdown,
    ToggleMode,
    Close,
}

pub struct Launcher {
    pub open: bool,
    pub query: String,
    pub sel: usize,
    t_open: u64,
    t_close: u64,
}

impl Launcher {
    pub fn new() -> Launcher {
        Launcher { open: false, query: String::new(), sel: 0, t_open: 0, t_close: 0 }
    }

    pub fn toggle(&mut self) {
        if self.open {
            return self.close();
        }
        self.open = true;
        self.t_open = crate::drivers::pit::ms();
        self.query.clear();
        self.sel = 0;
    }

    pub fn progress(&self, now: u64) -> Option<i32> {
        if self.open {
            Some(super::desktop::ease(now, self.t_open, 150))
        } else if now.saturating_sub(self.t_close) < 150 && self.t_close != 0 {
            Some(256 - super::desktop::ease(now, self.t_close, 150))
        } else {
            None
        }
    }
    pub fn animating(&self, now: u64) -> bool {
        (self.open && now.saturating_sub(self.t_open) < 190) || (!self.open && self.t_close != 0 && now.saturating_sub(self.t_close) < 190)
    }
    pub fn close(&mut self) {
        if self.open {
            self.t_close = crate::drivers::pit::ms();
        }
        self.open = false;
        self.query.clear();
        self.sel = 0;
    }

    pub fn rect(&self, screen_h: i32) -> Rect {
        Rect::new(8, screen_h - PANEL_H - 8 - H, W, H)
    }

    fn matches(&self) -> Vec<AppKind> {
        let q = self.query.to_lowercase();
        AppKind::all().into_iter().filter(|k| q.is_empty() || k.label().to_lowercase().contains(&q) || k.blurb().to_lowercase().contains(&q)).collect()
    }

    fn row_rect(r: Rect, i: usize) -> Rect {
        Rect::new(r.x + 10, r.y + 96 + i as i32 * 46, r.w - 20, 42)
    }
    fn footer_btn(r: Rect, i: i32) -> Rect {
        Rect::new(r.x + 10 + i * 112, r.y + r.h - 46, 108, 34)
    }

    pub fn key(&mut self, e: KeyEvent) -> Option<Act> {
        match e.key {
            Key::Esc => return Some(Act::Close),
            Key::Enter => {
                let m = self.matches();
                if let Some(k) = m.get(self.sel) {
                    return Some(Act::Open(*k));
                }
            }
            Key::Up => self.sel = self.sel.saturating_sub(1),
            Key::Down => self.sel = (self.sel + 1).min(self.matches().len().saturating_sub(1)),
            Key::Backspace => {
                self.query.pop();
                self.sel = 0;
            }
            Key::Char(c) if !e.ctrl && !e.alt => {
                self.query.push(c);
                self.sel = 0;
            }
            _ => {}
        }
        None
    }

    pub fn click(&mut self, x: i32, y: i32, screen_h: i32) -> Option<Act> {
        let r = self.rect(screen_h);
        if !r.contains(x, y) {
            return Some(Act::Close);
        }
        for (i, k) in self.matches().iter().enumerate() {
            if Self::row_rect(r, i).contains(x, y) {
                return Some(Act::Open(*k));
            }
        }
        if Self::footer_btn(r, 0).contains(x, y) {
            return Some(Act::ToggleMode);
        }
        if Self::footer_btn(r, 1).contains(x, y) {
            return Some(Act::Restart);
        }
        if Self::footer_btn(r, 2).contains(x, y) {
            return Some(Act::Shutdown);
        }
        None
    }

    pub fn draw(&self, c: &Canvas, mx: i32, my: i32, yoff: i32) {
        let mut r = self.rect(c.h);
        r.y += yoff;
        c.shadow(r.x, r.y, r.w, r.h, 12, 14, 110, 6);
        c.fill_round(r.x, r.y, r.w, r.h, 12, col::win(), 255);
        c.ring_round(r.x, r.y, r.w, r.h, 12, col::accent(), 110);

        let (sx, sy, sw, sh) = (r.x + 12, r.y + 12, r.w - 24, 40);
        c.fill_round(sx, sy, sw, sh, 8, col::raised(), 255);
        c.ring_round(sx, sy, sw, sh, 8, col::accent(), 190);
        c.circle(sx + 20, sy + 19, 7, col::dim(), 255);
        c.circle(sx + 20, sy + 19, 5, col::raised(), 255);
        c.thick_line(sx + 25, sy + 24, sx + 30, sy + 29, 1, col::dim());
        if self.query.is_empty() {
            c.text_center_y(sx + 42, sy, sh, "Search applications", col::faint());
        } else {
            let w = c.text_center_y(sx + 42, sy, sh, &self.query, col::fg());
            c.fill_rect(sx + 42 + w + 1, sy + 11, 2, 18, col::accent());
        }
        if self.query.is_empty() {
            c.fill_rect(sx + 41, sy + 11, 2, 18, col::accent());
        }

        c.text_small(r.x + 20, r.y + 70, "APPLICATIONS", col::faint());
        let m = self.matches();
        for (i, k) in m.iter().enumerate() {
            let rr = Self::row_rect(r, i);
            let hov = rr.contains(mx, my);
            let active = i == self.sel;
            if active || hov {
                c.fill_round(rr.x, rr.y, rr.w, rr.h, 8, col::accent(), if active { 60 } else { 28 });
            }
            icons::draw(c, k.icon(), rr.x + 10, rr.y + 9, 24, k.color(), if active { gfx::blend(col::win(), col::accent(), 60) } else if hov { gfx::blend(col::win(), col::accent(), 28) } else { col::win() });
            c.text(rr.x + 48, rr.y + 4, k.label(), col::fg());
            c.text_small(rr.x + 48, rr.y + 23, k.blurb(), col::dim());
        }
        if m.is_empty() {
            c.text(r.x + 20, r.y + 104, "No matching applications", col::dim());
        }

        c.hspan(r.x + 1, r.y + r.h - 58, r.w - 2, col::fg(), 24);
        let labels = [(if crate::gui::dark() { "Light" } else { "Dark" }, if crate::gui::dark() { icons::Icon::Sun } else { icons::Icon::Moon }), ("Restart", icons::Icon::Restart), ("Shut down", icons::Icon::Power)];
        for (i, (l, ic)) in labels.iter().enumerate() {
            let b = Self::footer_btn(r, i as i32);
            let hov = b.contains(mx, my);
            if hov {
                c.fill_round(b.x, b.y, b.w, b.h, 8, if i == 2 { col::danger() } else { col::accent() }, 40);
            }
            let icc = col::dim();
            icons::draw(c, *ic, b.x + 10, b.y + 9, 16, icc, if hov { gfx::blend(col::win(), if i == 2 { col::danger() } else { col::accent() }, 40) } else { col::win() });
            c.text_center_y(b.x + 34, b.y, b.h, l, col::fg());
        }
    }
}
