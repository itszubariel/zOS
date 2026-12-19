use super::col;
use crate::gfx::{self, Canvas};

pub fn button(c: &Canvas, x: i32, y: i32, w: i32, h: i32, label: &str, hover: bool, primary: bool) {
    if primary {
        let base = col::accent();
        c.fill_round(x, y, w, h, 6, if hover { gfx::blend(base, 0xFFFFFF, 40) } else { base }, 255);
    } else {
        c.fill_round(x, y, w, h, 6, if hover { gfx::blend(col::raised(), col::accent(), 30) } else { col::raised() }, 255);
        c.ring_round(x, y, w, h, 6, if hover { col::accent() } else { col::fg() }, if hover { 150 } else { 30 });
    }
    let tw = gfx::text_width(label);
    let tc = if primary { col::on_accent() } else { col::fg() };
    c.text_center_y(x + (w - tw) / 2, y, h, label, tc);
}

pub fn hit(px: i32, py: i32, x: i32, y: i32, w: i32, h: i32) -> bool {
    px >= x && py >= y && px < x + w && py < y + h
}

pub fn scrollbar(c: &Canvas, x: i32, y: i32, h: i32, total: i32, visible: i32, offset: i32) {
    if total <= visible || total == 0 {
        return;
    }
    let th = (h * visible / total).max(24);
    let ty = y + (h - th) * offset / (total - visible).max(1);
    c.fill_round(x, ty, 5, th, 2, col::accent(), 120);
}

pub fn selection(c: &Canvas, x: i32, y: i32, w: i32, h: i32, strong: bool) {
    c.fill_round(x, y, w, h, 6, col::accent(), if strong { 70 } else { 28 });
    if strong {
        c.fill_round(x, y + 6, 3, h - 12, 1, col::accent(), 255);
    }
}
