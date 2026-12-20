use gfx::{self, Canvas};
use kernel::drivers::keyboard::{Key, KeyEvent};
use kernel::drivers::rtc::{self, DateTime};
use wm::app::{App, MouseEv, MouseKind};
use wm::{col, widgets};
use alloc::format;
use alloc::string::String;

const UNIT: [(i32, i32); 60] = [(0, -1000), (105, -995), (208, -978), (309, -951), (407, -914), (500, -866), (588, -809), (669, -743), (743, -669), (809, -588), (866, -500), (914, -407), (951, -309), (978, -208), (995, -105), (1000, 0), (995, 105), (978, 208), (951, 309), (914, 407), (866, 500), (809, 588), (743, 669), (669, 743), (588, 809), (500, 866), (407, 914), (309, 951), (208, 978), (105, 995), (0, 1000), (-105, 995), (-208, 978), (-309, 951), (-407, 914), (-500, 866), (-588, 809), (-669, 743), (-743, 669), (-809, 588), (-866, 500), (-914, 407), (-951, 309), (-978, 208), (-995, 105), (-1000, 0), (-995, -105), (-978, -208), (-951, -309), (-914, -407), (-866, -500), (-809, -588), (-743, -669), (-669, -743), (-588, -809), (-500, -866), (-407, -914), (-309, -951), (-208, -978), (-105, -995)];

fn leap(y: i32) -> bool {
    (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
}

pub fn days_in(y: i32, m: i32) -> i32 {
    match m {
        2 => if leap(y) { 29 } else { 28 },
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

pub struct Clock {
    now: DateTime,
    year: i32,
    month: i32,
    mx: i32,
    my: i32,
    w: i32,
}

impl Clock {
    pub fn new() -> Clock {
        let now = rtc::now();
        Clock { year: now.year as i32, month: now.month as i32, now, mx: -1, my: -1, w: 360 }
    }

    fn shift(&mut self, dm: i32) {
        let t = self.year * 12 + (self.month - 1) + dm;
        self.year = t.div_euclid(12);
        self.month = t.rem_euclid(12) + 1;
    }
    fn today(&mut self) {
        self.year = self.now.year as i32;
        self.month = self.now.month as i32;
    }
    fn nav_rects(w: i32, top: i32) -> [(i32, i32, i32, i32); 3] {
        [(16, top, 30, 28), (w - 46, top, 30, 28), (w / 2 - 34, top + 262, 68, 28)]
    }
}

impl App for Clock {
    fn title(&self) -> String {
        format!("{:02}:{:02}", self.now.hour, self.now.min)
    }
    fn min_size(&self) -> (i32, i32) {
        (340, 570)
    }
    fn tick(&mut self, _now_ms: u64) -> bool {
        let n = rtc::now();
        let changed = n.sec != self.now.sec || n.min != self.now.min || n.day != self.now.day;
        self.now = n;
        changed
    }
    fn key(&mut self, e: KeyEvent) {
        match e.key {
            Key::Left => self.shift(-1),
            Key::Right => self.shift(1),
            Key::Up | Key::PageUp => self.shift(-12),
            Key::Down | Key::PageDown => self.shift(12),
            Key::Home | Key::Char('t') => self.today(),
            _ => {}
        }
    }
    fn mouse(&mut self, e: MouseEv) {
        self.mx = e.x;
        self.my = e.y;
        if let MouseKind::Down(1) = e.kind {
            let n = Self::nav_rects(self.w, 268);
            if widgets::hit(e.x, e.y, n[0].0, n[0].1, n[0].2, n[0].3) {
                self.shift(-1);
            } else if widgets::hit(e.x, e.y, n[1].0, n[1].1, n[1].2, n[1].3) {
                self.shift(1);
            } else if widgets::hit(e.x, e.y, n[2].0, n[2].1, n[2].2, n[2].3) {
                self.today();
            }
        }
    }
    fn draw(&mut self, c: &Canvas, _focused: bool) {
        self.w = c.w;
        c.fill(col::win());
        let cx = c.w / 2;
        let (cy, r) = (96, 74);
        c.circle(cx, cy, r + 2, col::raised(), 255);
        c.circle(cx, cy, r, col::win(), 255);
        c.ring_round(cx - r, cy - r, r * 2, r * 2, r, col::fg(), 40);
        for i in 0..12 {
            let (ux, uy) = UNIT[i * 5];
            let (a, b) = (r - if i % 3 == 0 { 12 } else { 7 }, r - 2);
            c.thick_line(cx + ux * a / 1000, cy + uy * a / 1000, cx + ux * b / 1000, cy + uy * b / 1000, 1, if i % 3 == 0 { col::fg() } else { col::dim() });
        }
        let hi = ((self.now.hour as usize % 12) * 5 + self.now.min as usize / 12) % 60;
        let hand = |i: usize, len: i32, t: i32, color: u32| {
            let (ux, uy) = UNIT[i];
            c.thick_line(cx, cy, cx + ux * len / 1000, cy + uy * len / 1000, t, color);
        };
        hand(hi, r * 5 / 10, 3, col::fg());
        hand(self.now.min as usize % 60, r * 75 / 100, 2, col::fg());
        hand(self.now.sec as usize % 60, r * 85 / 100, 1, col::accent());
        c.circle(cx, cy, 4, col::accent(), 255);

        let time = format!("{:02}:{:02}:{:02}", self.now.hour, self.now.min, self.now.sec);
        let tw = gfx::text_width_sz(&time, 26, true);
        c.text_sz(cx - tw / 2, 184, &time, col::fg(), 26, true);
        let date = format!("{} {} {} {}", rtc::DAYS[rtc::weekday(self.now.year, self.now.month, self.now.day)], self.now.day, rtc::MONTHS[(self.now.month as usize).clamp(1, 12) - 1], self.now.year);
        c.text(cx - gfx::text_width(&date) / 2, 220, &date, col::dim());

        c.hspan(16, 252, c.w - 32, col::fg(), 24);
        let top = 268;
        let title = format!("{} {}", rtc::MONTHS[(self.month as usize).clamp(1, 12) - 1], self.year);
        c.text_sz(cx - gfx::text_width_sz(&title, 16, true) / 2, top + 4, &title, col::fg(), 16, true);
        let n = Self::nav_rects(c.w, top);
        widgets::button(c, n[0].0, n[0].1, n[0].2, n[0].3, "<", widgets::hit(self.mx, self.my, n[0].0, n[0].1, n[0].2, n[0].3), false);
        widgets::button(c, n[1].0, n[1].1, n[1].2, n[1].3, ">", widgets::hit(self.mx, self.my, n[1].0, n[1].1, n[1].2, n[1].3), false);

        let cell = (c.w - 32) / 7;
        for (i, d) in ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"].iter().enumerate() {
            c.text_small(16 + i as i32 * cell + (cell - gfx::text_width_sz(d, 12, false)) / 2, top + 40, d, col::faint());
        }
        let first = rtc::weekday(self.year as u16, self.month as u8, 1) as i32;
        for day in 1..=days_in(self.year, self.month) {
            let slot = first + day - 1;
            let (x, y) = (16 + (slot % 7) * cell, top + 62 + (slot / 7) * 32);
            let is_today = self.year == self.now.year as i32 && self.month == self.now.month as i32 && day == self.now.day as i32;
            if is_today {
                c.fill_round(x + 2, y, cell - 4, 28, 7, col::accent(), 255);
            }
            let label = format!("{}", day);
            let color = if is_today { col::on_accent() } else if slot % 7 == 0 { col::dim() } else { col::fg() };
            c.text(x + (cell - gfx::text_width(&label)) / 2, y + 5, &label, color);
        }
        widgets::button(c, n[2].0, n[2].1, n[2].2, n[2].3, "Today", widgets::hit(self.mx, self.my, n[2].0, n[2].1, n[2].2, n[2].3), false);
    }
}
