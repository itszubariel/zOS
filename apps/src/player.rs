use gfx::Canvas;
use kernel::drivers::audio;
use kernel::drivers::keyboard::{Key, KeyEvent};
use kernel::fs;
use wm::app::{App, MouseEv, MouseKind};
use wm::{col, widgets};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

const ROW_H: i32 = 30;
const HEAD_H: i32 = 56;
const FOOT_H: i32 = 64;

struct Track {
    name: String,
    path: String,
    ms: u32,
}

pub struct Player {
    dir: String,
    tracks: Vec<Track>,
    sel: usize,
    playing: Option<usize>,
    started: u64,
    now: u64,
    note: String,
    mx: i32,
    my: i32,
    w: i32,
    h: i32,
}

fn wav_ms(d: &[u8]) -> u32 {
    let mut pos = 12;
    let (mut rate, mut bytes_per_frame, mut data_len) = (0u32, 0u32, 0u32);
    while pos + 8 <= d.len() {
        let id = &d[pos..pos + 4];
        let len = u32::from_le_bytes([d[pos + 4], d[pos + 5], d[pos + 6], d[pos + 7]]) as usize;
        if id == b"fmt " && pos + 8 + 16 <= d.len() {
            let b = &d[pos + 8..];
            rate = u32::from_le_bytes([b[4], b[5], b[6], b[7]]);
            bytes_per_frame = u16::from_le_bytes([b[12], b[13]]) as u32;
        } else if id == b"data" {
            data_len = len.min(d.len() - pos - 8) as u32;
        }
        pos += 8 + len + (len & 1);
    }
    if rate == 0 || bytes_per_frame == 0 { 0 } else { (data_len as u64 / bytes_per_frame as u64 * 1000 / rate as u64) as u32 }
}

impl Player {
    pub fn new(arg: Option<String>) -> Player {
        let dir = arg.filter(|a| fs::fs().is_dir(a)).unwrap_or_else(|| String::from("/home/guest/Music"));
        let mut p = Player { dir, tracks: Vec::new(), sel: 0, playing: None, started: 0, now: 0, note: String::new(), mx: -1, my: -1, w: 520, h: 400 };
        p.scan();
        p
    }

    fn scan(&mut self) {
        self.tracks.clear();
        let mut names: Vec<String> = fs::fs().list(&self.dir).into_iter().filter(|(n, d, _)| !*d && n.to_lowercase().ends_with(".wav")).map(|(n, _, _)| n).collect();
        names.sort();
        for n in names {
            let path = format!("{}/{}", self.dir.trim_end_matches('/'), n);
            let ms = fs::fs().read(&path).map(|d| wav_ms(d)).unwrap_or(0);
            self.tracks.push(Track { name: n, path, ms });
        }
        self.sel = self.sel.min(self.tracks.len().saturating_sub(1));
    }

    fn play(&mut self, i: usize) {
        let Some(t) = self.tracks.get(i) else { return };
        if !audio::present() {
            self.note = String::from("No sound card found (QEMU: add -device AC97)");
            return;
        }
        audio::stop();
        let data = fs::fs().read(&t.path).cloned().unwrap_or_default();
        match audio::play_wav(&data) {
            Ok(ms) => {
                self.playing = Some(i);
                self.started = self.now;
                self.tracks[i].ms = ms;
                self.note.clear();
            }
            Err(e) => self.note = e,
        }
    }

    fn stop(&mut self) {
        audio::stop();
        self.playing = None;
    }

    fn vol(&mut self, d: i32) {
        let v = (audio::volume() as i32 + d).clamp(0, 100);
        audio::set_volume(v as u8);
    }

    fn buttons(&self) -> [(i32, i32, i32, i32); 4] {
        let y = self.h - FOOT_H + 14;
        [(16, y, 84, 34), (108, y, 84, 34), (self.w - 150, y, 36, 34), (self.w - 52, y, 36, 34)]
    }
}

impl App for Player {
    fn title(&self) -> String {
        match self.playing.and_then(|i| self.tracks.get(i)) {
            Some(t) => format!("Player - {}", t.name),
            None => String::from("Player"),
        }
    }

    fn min_size(&self) -> (i32, i32) {
        (400, 300)
    }

    fn tick(&mut self, now_ms: u64) -> bool {
        self.now = now_ms;
        if let Some(i) = self.playing {
            if !audio::busy() {
                self.playing = None;
                let _ = i;
                return true;
            }
            return now_ms % 200 < 20;
        }
        false
    }

    fn key(&mut self, e: KeyEvent) {
        match e.key {
            Key::Up => self.sel = self.sel.saturating_sub(1),
            Key::Down => self.sel = (self.sel + 1).min(self.tracks.len().saturating_sub(1)),
            Key::Enter => self.play(self.sel),
            Key::Char(' ') => {
                if self.playing.is_some() {
                    self.stop();
                } else {
                    self.play(self.sel);
                }
            }
            Key::Char('+') | Key::Char('=') => self.vol(10),
            Key::Char('-') => self.vol(-10),
            Key::Char('r') => self.scan(),
            _ => {}
        }
    }

    fn mouse(&mut self, e: MouseEv) {
        self.mx = e.x;
        self.my = e.y;
        if let MouseKind::Down(1) = e.kind {
            if e.y >= HEAD_H && e.y < self.h - FOOT_H {
                let i = ((e.y - HEAD_H) / ROW_H) as usize;
                if i < self.tracks.len() {
                    self.sel = i;
                    self.play(i);
                }
                return;
            }
            let b = self.buttons();
            if widgets::hit(e.x, e.y, b[0].0, b[0].1, b[0].2, b[0].3) {
                self.play(self.sel);
            } else if widgets::hit(e.x, e.y, b[1].0, b[1].1, b[1].2, b[1].3) {
                self.stop();
            } else if widgets::hit(e.x, e.y, b[2].0, b[2].1, b[2].2, b[2].3) {
                self.vol(-10);
            } else if widgets::hit(e.x, e.y, b[3].0, b[3].1, b[3].2, b[3].3) {
                self.vol(10);
            }
        }
    }

    fn draw(&mut self, c: &Canvas, _focused: bool) {
        self.w = c.w;
        self.h = c.h;
        c.fill(col::win());
        c.text_sz(16, 14, "Music", col::fg(), 18, true);
        c.text_small(16, 38, &self.dir, col::faint());
        c.hspan(0, HEAD_H - 1, c.w, col::fg(), 24);
        if self.tracks.is_empty() {
            c.text(16, HEAD_H + 16, "No .wav files here.", col::dim());
        }
        for (i, t) in self.tracks.iter().enumerate() {
            let y = HEAD_H + i as i32 * ROW_H;
            if y + ROW_H > c.h - FOOT_H {
                break;
            }
            if i == self.sel {
                widgets::selection(c, 8, y, c.w - 16, ROW_H - 2, true);
            }
            let color = col::fg();
            let mark = if self.playing == Some(i) { ">" } else { " " };
            c.text(16, y + 6, mark, color);
            c.text(36, y + 6, &t.name, color);
            let dur = format!("{}:{:02}", t.ms / 60000, t.ms / 1000 % 60);
            c.text(c.w - 24 - gfx::text_width(&dur), y + 6, &dur, col::dim());
        }
        let fy = c.h - FOOT_H;
        c.hspan(0, fy, c.w, col::fg(), 24);
        let b = self.buttons();
        let hov = |r: (i32, i32, i32, i32)| widgets::hit(self.mx, self.my, r.0, r.1, r.2, r.3);
        widgets::button(c, b[0].0, b[0].1, b[0].2, b[0].3, "Play", hov(b[0]), true);
        widgets::button(c, b[1].0, b[1].1, b[1].2, b[1].3, "Stop", hov(b[1]), false);
        widgets::button(c, b[2].0, b[2].1, b[2].2, b[2].3, "-", hov(b[2]), false);
        widgets::button(c, b[3].0, b[3].1, b[3].2, b[3].3, "+", hov(b[3]), false);
        let vol = format!("{}%", audio::volume());
        c.text(self.w - 84 - gfx::text_width(&vol) / 2, fy + 22, &vol, col::fg());
        let status = if !self.note.is_empty() {
            self.note.clone()
        } else if let Some(i) = self.playing {
            let el = self.now.saturating_sub(self.started) / 1000;
            format!("{}  {}:{:02} / {}:{:02}", self.tracks[i].name, el / 60, el % 60, self.tracks[i].ms / 60000, self.tracks[i].ms / 1000 % 60)
        } else if audio::present() {
            format!("{}  -  Enter plays, Space stops, +/- volume", audio::device_name())
        } else {
            String::from("no sound card")
        };
        c.text_small(204, fy + 24, &status, col::dim());
    }
}
