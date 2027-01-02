use kernel::drivers::pit;
use gfx::{self, icons, Canvas};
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
        let ice = 0xCFE3FF;
        c.fill(0x07080B);
        let (cx, cy) = (w / 2, h / 2 - 30);
        icons::draw(c, icons::Icon::About, cx - 40, cy - 64, 80, ice, 0x07080B);
        let name = "zOS";
        let nw = gfx::text_width_sz(name, 30, true);
        c.text_sz(cx - nw / 2, cy + 34, name, 0xFFFFFF, 30, true);
        let (segs, sw, gap, sh) = (20, 10, 4, 6);
        let bw = segs * (sw + gap) - gap;
        let (bx, by) = (cx - bw / 2, cy + 104);
        let lit = segs * self.shown / 100;
        for i in 0..segs {
            let x = bx + i * (sw + gap);
            if i < lit {
                c.fill_rect(x, by, sw, sh, ice);
            } else {
                c.blend_rect(x, by, sw, sh, ice, 36);
            }
        }
        if let Some(l) = self.log.last() {
            let lw = gfx::text_width(l);
            c.text_a(cx - lw / 2, by + 24, l, 0xFFFFFF, 130);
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
                kernel::arch::wait_for_interrupt();
            }
        }
    }
}
