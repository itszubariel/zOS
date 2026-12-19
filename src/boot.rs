use crate::drivers::pit;
use crate::gfx::{self, icons, Canvas};
use alloc::string::String;
use alloc::vec::Vec;

pub struct Splash {
    log: Vec<String>,
    progress: i32,
    shown: i32,
}

impl Splash {
    pub fn new() -> Splash {
        Splash { log: Vec::new(), progress: 0, shown: 0 }
    }

    fn draw(&self, c: &Canvas) {
        let (w, h) = (c.w, c.h);
        c.fill(0x000000);
        let (cx, cy) = (w / 2, h / 2 - 30);
        icons::draw(c, icons::Icon::About, cx - 36, cy - 50, 72, 0xFFFFFF, 0x000000);
        let name = "zOS";
        let nw = gfx::text_width_sz(name, 30, true);
        c.text_sz(cx - nw / 2, cy + 40, name, 0xFFFFFF, 30, true);
        let (bw, by) = (220, cy + 104);
        c.fill_round(cx - bw / 2, by, bw, 2, 1, 0xFFFFFF, 40);
        let fill = bw * self.shown / 100;
        if fill > 0 {
            c.fill_round(cx - bw / 2, by, fill.max(2), 2, 1, 0xFFFFFF, 255);
        }
        if let Some(l) = self.log.last() {
            let lw = gfx::text_width(l);
            c.text_a(cx - lw / 2, by + 18, l, 0xFFFFFF, 130);
        }
    }

    pub fn step(&mut self, msg: &str, progress: i32, hold_ms: u64) {
        self.log.push(String::from(msg));
        self.progress = progress;
        let start = pit::ms();
        loop {
            let t = pit::ms();
            self.shown += (self.progress - self.shown + 3) / 4;
            if self.shown > self.progress {
                self.shown = self.progress;
            }
            self.draw(&gfx::canvas());
            gfx::present();
            if t - start >= hold_ms && self.shown >= self.progress {
                break;
            }
            let next = t + 16;
            while pit::ms() < next {
                crate::arch::wait_for_interrupt();
            }
        }
    }
}
