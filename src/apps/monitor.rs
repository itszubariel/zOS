use crate::drivers::pit;
use crate::gfx::{self, Canvas};
use crate::gui::app::App;
use crate::gui::col;
use crate::gui::desktop::CPU_PCT;
use alloc::string::String;
use core::sync::atomic::Ordering;

const N: usize = 60;

pub struct Monitor {
    cpu: [u8; N],
    mem: [u8; N],
    last: u64,
    brand: String,
}

impl Monitor {
    pub fn new() -> Monitor {
        let info = crate::arch::cpu_info();
        Monitor { cpu: [0; N], mem: [0; N], last: 0, brand: String::from(info.brand_str()) }
    }
}

fn graph(c: &Canvas, x: i32, y: i32, w: i32, h: i32, data: &[u8; N], title: &str, value: &str, accent: u32) {
    c.fill_round(x, y, w, h, 10, col::win_alt(), 255);
    c.ring_round(x, y, w, h, 10, col::fg(), 30);
    c.text_small(x + 16, y + 14, title, col::dim());
    let vw = gfx::text_width_sz(value, 22, true);
    c.text_sz(x + w - vw - 16, y + 8, value, col::fg(), 22, true);
    let (gx, gy, gw, gh) = (x + 16, y + 48, w - 32, h - 64);
    for i in 0..=2 {
        c.hspan(gx, gy + gh * i / 2, gw, col::fg(), 18);
    }
    let colw = (gw / N as i32).max(1);
    for i in 0..N {
        let bh = data[i] as i32 * gh / 100;
        if bh > 0 {
            let bx = gx + i as i32 * gw / N as i32;
            c.blend_rect(bx, gy + gh - bh, colw - 1, bh, accent, 60);
            c.hspan(bx, gy + gh - bh, colw - 1, accent, 255);
        }
    }
}

impl App for Monitor {
    fn title(&self) -> String {
        String::from("System Monitor")
    }
    fn min_size(&self) -> (i32, i32) {
        (460, 340)
    }
    fn tick(&mut self, now: u64) -> bool {
        if now - self.last >= 500 {
            self.last = now;
            self.cpu.copy_within(1.., 0);
            self.mem.copy_within(1.., 0);
            self.cpu[N - 1] = CPU_PCT.load(Ordering::Relaxed).min(100) as u8;
            let used = crate::mem::heap::ALLOCATOR.used() * 100 / crate::mem::heap::HEAP_SIZE;
            self.mem[N - 1] = used.clamp(1, 100) as u8;
            return true;
        }
        false
    }

    fn draw(&mut self, c: &Canvas, _focused: bool) {
        c.fill(col::win());
        let pad = 16;
        let gw = (c.w - pad * 3) / 2;
        let gh = (c.h - 170).clamp(120, 220);
        graph(c, pad, pad, gw, gh, &self.cpu, "CPU LOAD", &alloc::format!("{}%", self.cpu[N - 1]), col::accent());
        let used = crate::mem::heap::ALLOCATOR.used();
        graph(c, pad * 2 + gw, pad, gw, gh, &self.mem, "KERNEL HEAP", &alloc::format!("{} MB", used / (1024 * 1024)), crate::gui::app::AppKind::Paint.color());

        let y = pad * 2 + gh;
        let fb = &gfx::screen().fb;
        let s = pit::ms() / 1000;
        let rows = [
            ("Processor", self.brand.clone()),
            ("Memory", alloc::format!("{} MiB RAM, {} MiB kernel heap", crate::ram_bytes() / (1024 * 1024), crate::mem::heap::HEAP_SIZE / (1024 * 1024))),
            ("Display", alloc::format!("{}x{}", fb.width, fb.height)),
            ("Uptime", alloc::format!("{}h {:02}m {:02}s", s / 3600, (s / 60) % 60, s % 60)),
            ("Storage", if crate::drivers::ata::sectors() > 0 { alloc::format!("{} MiB ATA disk", crate::drivers::ata::sectors() / 2048) } else { String::from("none (RAM only)") }),
        ];
        let bh = c.h - y - pad;
        c.fill_round(pad, y, c.w - pad * 2, bh, 10, col::win_alt(), 255);
        c.ring_round(pad, y, c.w - pad * 2, bh, 10, col::fg(), 30);
        for (i, (k, v)) in rows.iter().enumerate() {
            let ry = y + 12 + i as i32 * 24;
            if ry + 20 > y + bh {
                break;
            }
            c.text(pad + 18, ry, k, col::dim());
            c.text(pad + 120, ry, v, col::fg());
        }
    }
}
