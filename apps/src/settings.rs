use gfx::{self, Canvas};
use kernel::drivers::keyboard::{Key, KeyEvent};
use kernel::fs;
use wm::app::{Action, App, MouseEv, MouseKind};
use wm::{col, widgets};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

const PAD: i32 = 24;

pub struct Settings {
    rows: Vec<(String, String)>,
    mx: i32,
    my: i32,
    seg_w: i32,
    last: u64,
    editing: Option<String>,
    replace: bool,
    note: String,
    width: i32,
}

fn collect() -> Vec<(String, String)> {
    let fb = &gfx::screen().fb;
    let mut r = Vec::new();
    r.push((String::from("Hostname"), fs::hostname()));
    r.push((String::from("Version"), format!("zOS {}", kernel::VERSION)));
    r.push((String::from("Display"), format!("{} x {}", fb.width, fb.height)));
    r.push((String::from("Memory"), format!("{} MiB", kernel::mem::ram_bytes() / (1024 * 1024))));
    let cpu = kernel::arch::cpu_info();
    r.push((String::from("Processor"), String::from(cpu.brand_str().trim())));
    if kernel::drivers::usb::present() {
        let n = kernel::drivers::usb::devices();
        r.push((String::from("USB"), format!("xHCI, {} input device{}", n, if n == 1 { "" } else { "s" })));
    } else {
        r.push((String::from("USB"), String::from("no controller found")));
    }
    r.push((String::from("CPU cores"), format!("{} online", kernel::arch::smp::cores())));
    if kernel::drivers::audio::present() {
        r.push((String::from("Sound"), format!("{}, volume {}%", kernel::drivers::audio::device_name(), kernel::drivers::audio::volume())));
    } else {
        r.push((String::from("Sound"), String::from("no sound card found")));
    }
    let disks = kernel::drivers::block::disks().len();
    let vols = kernel::fs::mount::mounts().len();
    r.push((String::from("Storage"), if disks == 0 { String::from("no SATA or NVMe disks") } else { format!("{} disk{}, {} volume{} mounted under /mnt", disks, if disks == 1 { "" } else { "s" }, vols, if vols == 1 { "" } else { "s" }) }));
    if net::present() {
        let m = net::net().mac;
        r.push((String::from("Link"), String::from(if net::link_up() { "up" } else { "down" })));
        r.push((String::from("MAC"), format!("{:02x}:{:02x}:{:02x}:{:02x}:{:02x}:{:02x}", m[0], m[1], m[2], m[3], m[4], m[5])));
        match net::config() {
            Some(c) => r.push((String::from("Address"), format!("{}/{}", c.ip, c.prefix))),
            None => r.push((String::from("Address"), String::from("waiting for DHCP"))),
        }
    } else {
        r.push((String::from("Network"), String::from("no adapter found")));
    }
    r
}

impl Settings {
    pub fn new() -> Settings {
        Settings { rows: collect(), mx: -1, my: -1, seg_w: 480, last: 0, editing: None, replace: false, note: String::new(), width: 480 }
    }
    fn host_box(w: i32) -> (i32, i32, i32, i32) {
        (PAD + 104, 176, w - PAD * 2 - 104, 28)
    }
    fn seg(c_w: i32) -> [(i32, i32, i32, i32); 2] {
        let w = (c_w - PAD * 2 - 8) / 2;
        [(PAD, 74, w, 36), (PAD + w + 8, 74, w, 36)]
    }
}

impl App for Settings {
    fn title(&self) -> String {
        String::from("Settings")
    }
    fn min_size(&self) -> (i32, i32) {
        (380, 400)
    }
    fn tick(&mut self, now_ms: u64) -> bool {
        if now_ms.saturating_sub(self.last) >= 2000 {
            self.last = now_ms;
            if self.editing.is_none() {
                self.rows = collect();
            }
            return true;
        }
        false
    }
    fn key(&mut self, e: KeyEvent) {
        let Some(buf) = self.editing.as_mut() else { return };
        match e.key {
            Key::Char(c) if !e.ctrl && !e.alt => {
                if self.replace {
                    buf.clear();
                    self.replace = false;
                }
                if buf.len() < 32 {
                    buf.push(c.to_ascii_lowercase());
                }
            }
            Key::Backspace => {
                if self.replace {
                    buf.clear();
                    self.replace = false;
                } else {
                    buf.pop();
                }
            }
            Key::Esc => {
                self.editing = None;
                self.note.clear();
            }
            Key::Enter => {
                let name = buf.clone();
                match fs::set_hostname(&name) {
                    Ok(()) => {
                        self.note = alloc::format!("Hostname saved as {}. New terminals use it.", name);
                        self.editing = None;
                        self.rows = collect();
                    }
                    Err(e) => self.note = String::from(e),
                }
            }
            _ => {}
        }
    }
    fn mouse(&mut self, e: MouseEv) {
        self.mx = e.x;
        self.my = e.y;
        if let MouseKind::Down(1) = e.kind {
            let hb = Self::host_box(self.width);
            if widgets::hit(e.x, e.y, hb.0, hb.1, hb.2, hb.3) {
                if self.editing.is_none() {
                    self.editing = Some(fs::hostname());
                    self.replace = true;
                    self.note.clear();
                }
                return;
            }
            if self.editing.is_some() {
                self.editing = None;
                self.note.clear();
            }
            let w = self.seg_w;
            let s = Self::seg(w);
            if widgets::hit(e.x, e.y, s[0].0, s[0].1, s[0].2, s[0].3) {
                wm::request(Action::SetDark(true));
            } else if widgets::hit(e.x, e.y, s[1].0, s[1].1, s[1].2, s[1].3) {
                wm::request(Action::SetDark(false));
            }
        }
    }
    fn draw(&mut self, c: &Canvas, _focused: bool) {
        self.seg_w = c.w;
        self.width = c.w;
        c.fill(col::win());
        c.text_sz(PAD, 18, "Appearance", col::fg(), 18, true);
        c.text_small(PAD, 50, "THEME", col::faint());
        let s = Self::seg(c.w);
        let dark = wm::dark();
        for (i, label) in ["Dark", "Light"].iter().enumerate() {
            let (x, y, w, h) = s[i];
            let on = (i == 0) == dark;
            let hov = widgets::hit(self.mx, self.my, x, y, w, h);
            widgets::button(c, x, y, w, h, label, hov, on);
        }
        c.hspan(PAD, 128, c.w - PAD * 2, col::fg(), 24);
        c.text_sz(PAD, 142, "System", col::fg(), 18, true);
        for (i, (k, v)) in self.rows.iter().enumerate() {
            let y = 180 + i as i32 * 28;
            c.text(PAD, y, k, col::dim());
            if i == 0 {
                let hb = Self::host_box(c.w);
                match &self.editing {
                    Some(buf) => {
                        c.fill_round(hb.0 - 6, hb.1 - 2, hb.2 + 6, hb.3, 6, col::raised(), 255);
                        c.rect_outline(hb.0 - 6, hb.1 - 2, hb.2 + 6, hb.3, col::accent(), 255);
                        c.text(hb.0, y, buf, col::fg());
                        let cx = hb.0 + gfx::text_width(buf);
                        c.fill_rect(cx + 1, y + 1, 2, 18, col::fg());
                    }
                    None => {
                        let hov = widgets::hit(self.mx, self.my, hb.0, hb.1, hb.2, hb.3);
                        c.text(PAD + 110, y, v, if hov { col::accent() } else { col::fg() });
                        c.text_small(c.w - PAD - 36, y + 3, "edit", if hov { col::accent() } else { col::faint() });
                    }
                }
                continue;
            }
            let mut v = v.clone();
            while gfx::text_width(&v) > c.w - PAD * 2 - 110 && v.len() > 4 {
                v.pop();
            }
            c.text(PAD + 110, y, &v, col::fg());
        }
        if self.editing.is_some() || !self.note.is_empty() {
            let msg = if self.editing.is_some() && self.note.is_empty() { "Type a name (a-z, 0-9, -), Enter saves, Esc cancels." } else { self.note.as_str() };
            c.text_small(PAD, c.h - 28, msg, col::dim());
        }
    }
}
