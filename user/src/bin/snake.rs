#![no_std]
#![no_main]

extern crate alloc;

use alloc::string::String;
use alloc::vec::Vec;
use ulib::gui::{self, Event, Key, Window};

const GW: i32 = 24;
const GH: i32 = 18;
const CELL: i32 = 20;

#[derive(Clone, Copy, PartialEq)]
enum State {
    Ready,
    Playing,
    Dead,
}

struct Rng(u32);

impl Rng {
    fn next(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }
}

struct Snake {
    body: Vec<(i32, i32)>,
    dir: (i32, i32),
    next_dir: (i32, i32),
    food: (i32, i32),
    state: State,
    score: u32,
    best: u32,
    last_step: u64,
    rng: Rng,
}

impl Snake {
    fn new() -> Snake {
        let mut s = Snake {
            body: Vec::new(),
            dir: (1, 0),
            next_dir: (1, 0),
            food: (0, 0),
            state: State::Ready,
            score: 0,
            best: 0,
            last_step: 0,
            rng: Rng(ulib::uptime_ms() as u32 | 0x9E37_79B1),
        };
        s.reset();
        s
    }

    fn reset(&mut self) {
        self.body = alloc::vec![(6, 9), (5, 9), (4, 9)];
        self.dir = (1, 0);
        self.next_dir = (1, 0);
        self.score = 0;
        self.place_food();
    }

    fn place_food(&mut self) {
        loop {
            let f = ((self.rng.next() % GW as u32) as i32, (self.rng.next() % GH as u32) as i32);
            if !self.body.contains(&f) {
                self.food = f;
                return;
            }
        }
    }

    fn step_ms(&self) -> u64 {
        (140u64).saturating_sub(self.score as u64 * 3).max(65)
    }

    fn key(&mut self, k: Key, now: u64) {
        let d = match k {
            Key::Up | Key::Char('w') => Some((0, -1)),
            Key::Down | Key::Char('s') => Some((0, 1)),
            Key::Left | Key::Char('a') => Some((-1, 0)),
            Key::Right | Key::Char('d') => Some((1, 0)),
            _ => None,
        };
        match self.state {
            State::Ready | State::Dead => {
                if matches!(k, Key::Char(' ') | Key::Enter) || d.is_some() {
                    if self.state == State::Dead {
                        self.reset();
                    }
                    self.state = State::Playing;
                    self.last_step = now;
                }
            }
            State::Playing => {
                if let Some(d) = d {
                    if (d.0 + self.dir.0, d.1 + self.dir.1) != (0, 0) {
                        self.next_dir = d;
                    }
                }
            }
        }
    }

    fn tick(&mut self, now: u64) -> bool {
        if self.state != State::Playing || now - self.last_step < self.step_ms() {
            return false;
        }
        self.last_step = now;
        self.dir = self.next_dir;
        let head = self.body[0];
        let nh = (head.0 + self.dir.0, head.1 + self.dir.1);
        if nh.0 < 0 || nh.1 < 0 || nh.0 >= GW || nh.1 >= GH || self.body[..self.body.len() - 1].contains(&nh) {
            self.state = State::Dead;
            self.best = self.best.max(self.score);
            return true;
        }
        self.body.insert(0, nh);
        if nh == self.food {
            self.score += 1;
            self.place_food();
        } else {
            self.body.pop();
        }
        true
    }

    fn draw(&self, g: &mut Window) {
        g.clear(gui::WIN);
        let (bw, bh) = (GW * CELL, GH * CELL);
        let ox = (g.w - bw) / 2;
        let oy = 52 + (g.h - 52 - bh - 12) / 2;
        g.text_sz(ox, 16, &alloc::format!("{}", self.score), gui::FG, 24, true);
        let best = alloc::format!("best {}", self.best.max(self.score));
        g.text_center_y(ox + bw - gui::text_width(&best), 12, 30, &best, gui::DIM);

        g.fill_round(ox, oy, bw, bh, 8, gui::WIN_ALT, 255);
        g.ring_round(ox, oy, bw, bh, 8, gui::ACCENT, 90);
        for y in 0..GH {
            for x in 0..GW {
                g.pixel_a(ox + x * CELL + CELL / 2, oy + y * CELL + CELL / 2, gui::FG, 40);
            }
        }
        let (fx, fy) = (ox + self.food.0 * CELL + CELL / 2, oy + self.food.1 * CELL + CELL / 2);
        g.circle(fx, fy, 7, gui::DANGER, 255);
        g.circle(fx, fy, 4, gui::WIN_ALT, 255);
        let n = self.body.len();
        for (i, (x, y)) in self.body.iter().enumerate() {
            let a = if self.state == State::Dead { 90 } else { 255 - (i * 150 / n.max(1)) as u32 };
            g.fill_round(ox + x * CELL + 2, oy + y * CELL + 2, CELL - 4, CELL - 4, 6, if i == 0 { gui::ACCENT } else { gui::FG }, a);
        }

        if self.state != State::Playing {
            g.fill_round(ox, oy, bw, bh, 8, gui::WIN, 215);
            let (title, sub) = if self.state == State::Dead { ("Game over", "Press Space to play again") } else { ("Snake", "Arrow keys or WASD. Press Space.") };
            let tw = gui::text_width_sz(title, 30, true);
            g.text_sz(ox + (bw - tw) / 2, oy + bh / 2 - 36, title, gui::FG, 30, true);
            let sw = gui::text_width(sub);
            g.text(ox + (bw - sw) / 2, oy + bh / 2 + 12, sub, gui::DIM);
        }
    }
}

#[unsafe(no_mangle)]
pub fn main(_args: &[&str]) -> i32 {
    let Some(mut g) = Window::open() else {
        ulib::println!("snake: needs a window (start it from the desktop)");
        return 1;
    };
    let mut game = Snake::new();
    let mut last_title = String::new();
    let mut dirty = true;
    loop {
        let now = ulib::uptime_ms();
        while let Some(e) = g.poll() {
            match e {
                Event::Key(k, _) => {
                    game.key(k, now);
                    dirty = true;
                }
                Event::Close => return 0,
                Event::Resize(..) | Event::Focus(_) => dirty = true,
                _ => {}
            }
        }
        if game.tick(now) {
            dirty = true;
        }
        let title = alloc::format!("Snake - {}", game.score);
        if title != last_title {
            g.set_title(&title);
            last_title = title;
        }
        if dirty {
            game.draw(&mut g);
            g.present();
            dirty = false;
        }
        ulib::sleep_ms(8);
    }
}
