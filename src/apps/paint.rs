use crate::gfx::{rgb, Canvas};
use crate::gui::app::{App, MouseEv, MouseKind};
use crate::gui::col;
use crate::gui::widgets::{button, hit};
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

const BW: usize = 2560;
const BH: usize = 1440;
const TOOL_H: i32 = 52;
const PALETTE: [u32; 10] = [
    rgb(10, 10, 10), rgb(90, 90, 90), rgb(170, 170, 170), rgb(255, 255, 255), rgb(220, 60, 60), rgb(240, 150, 40),
    rgb(240, 210, 60), rgb(60, 180, 100), rgb(60, 130, 240), rgb(150, 90, 230),
];

pub struct Paint {
    canvas: Vec<u32>,
    color: usize,
    size: i32,
    last: Option<(i32, i32)>,
    mx: i32,
    my: i32,
}

impl Paint {
    pub fn new() -> Paint {
        Paint { canvas: vec![rgb(250, 250, 250); BW * BH], color: 0, size: 3, last: None, mx: -1, my: -1 }
    }
    fn stroke(&mut self, x: i32, y: i32) {
        let c = Canvas::new(self.canvas.as_mut_ptr(), BW, BW, BH);
        let col = PALETTE[self.color];
        let (x, y) = (x.clamp(0, BW as i32 - 1), y.clamp(0, BH as i32 - 1));
        match self.last {
            Some((lx, ly)) => c.thick_line(lx, ly, x, y, self.size, col),
            None => c.circle(x, y, self.size, col, 255),
        }
        self.last = Some((x, y));
    }
}

impl App for Paint {
    fn title(&self) -> String {
        String::from("Paint")
    }
    fn min_size(&self) -> (i32, i32) {
        (500, 300)
    }

    fn mouse(&mut self, e: MouseEv) {
        self.mx = e.x;
        self.my = e.y;
        match e.kind {
            MouseKind::Down(1) => {
                if e.y < TOOL_H {
                    for i in 0..PALETTE.len() {
                        if hit(e.x, e.y, 14 + i as i32 * 30, 13, 26, 26) {
                            self.color = i;
                        }
                    }
                    let bx = 14 + PALETTE.len() as i32 * 30 + 14;
                    for (i, s) in [2, 5, 10].iter().enumerate() {
                        if hit(e.x, e.y, bx + i as i32 * 36, 10, 32, 32) {
                            self.size = *s;
                        }
                    }
                    if hit(e.x, e.y, bx + 118, 12, 64, 28) {
                        self.canvas.fill(rgb(250, 250, 250));
                    }
                } else {
                    self.stroke(e.x, e.y - TOOL_H);
                }
            }
            MouseKind::Move => {
                if self.last.is_some() {
                    self.stroke(e.x, e.y - TOOL_H);
                }
            }
            MouseKind::Up => self.last = None,
            _ => {}
        }
    }

    fn draw(&mut self, c: &Canvas, _focused: bool) {
        c.fill(col::win());
        let vw = (c.w as usize).min(BW) as i32;
        let vh = ((c.h - TOOL_H) as usize).min(BH) as i32;
        for j in 0..vh {
            let row = &self.canvas[j as usize * BW..j as usize * BW + vw as usize];
            c.blit(0, TOOL_H + j, row, vw, 1);
        }
        c.fill_rect(0, 0, c.w, TOOL_H, col::panel());
        c.hspan(0, TOOL_H - 1, c.w, col::fg(), 24);
        for (i, p) in PALETTE.iter().enumerate() {
            let x = 14 + i as i32 * 30;
            c.circle(x + 13, 26, 11, *p, 255);
            c.ring_round(x + 2, 15, 22, 22, 11, col::fg(), 50);
            if i == self.color {
                c.ring_round(x - 1, 12, 28, 28, 14, col::fg(), 255);
            }
        }
        let bx = 14 + PALETTE.len() as i32 * 30 + 14;
        for (i, s) in [2, 5, 10].iter().enumerate() {
            let x = bx + i as i32 * 36;
            if self.size == *s {
                c.fill_round(x, 10, 32, 32, 8, col::fg(), 30);
            }
            c.circle(x + 16, 26, *s.min(&11), col::fg(), 255);
        }
        button(c, bx + 118, 12, 64, 28, "Clear", hit(self.mx, self.my, bx + 118, 12, 64, 28), false);
    }
}
