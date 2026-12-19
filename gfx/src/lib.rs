#![no_std]
#![allow(static_mut_refs, clippy::missing_safety_doc)]

extern crate alloc;

pub mod font;
pub mod icons;

use kernel::mem::multiboot::Framebuffer;
use kernel::util::Global;
use alloc::vec;
use alloc::vec::Vec;

pub const fn rgb(r: u8, g: u8, b: u8) -> u32 {
    ((r as u32) << 16) | ((g as u32) << 8) | b as u32
}
pub fn lerp(a: u32, b: u32, t: u32) -> u32 {
    blend(a, b, t.min(255))
}

#[inline]
pub fn blend(dst: u32, src: u32, a: u32) -> u32 {
    if a >= 255 {
        return src;
    }
    if a == 0 {
        return dst;
    }
    let inv = 255 - a;
    let rb = (src & 0x00FF_00FF) * a + (dst & 0x00FF_00FF) * inv;
    let g = (src & 0x0000_FF00) * a + (dst & 0x0000_FF00) * inv;
    let rb = ((rb + 0x0080_0080 + ((rb >> 8) & 0x00FF_00FF)) >> 8) & 0x00FF_00FF;
    let g = ((g + 0x0000_8000 + ((g >> 8) & 0x0000_FF00)) >> 8) & 0x0000_FF00;
    rb | g
}

#[derive(Clone, Copy, Debug)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}
impl Rect {
    pub const fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Rect { x, y, w, h }
    }
    pub fn contains(&self, px: i32, py: i32) -> bool {
        px >= self.x && py >= self.y && px < self.x + self.w && py < self.y + self.h
    }
    pub fn intersect(&self, o: &Rect) -> Rect {
        let x0 = self.x.max(o.x);
        let y0 = self.y.max(o.y);
        let x1 = (self.x + self.w).min(o.x + o.w);
        let y1 = (self.y + self.h).min(o.y + o.h);
        Rect { x: x0, y: y0, w: (x1 - x0).max(0), h: (y1 - y0).max(0) }
    }
}

pub struct Screen {
    pub fb: Framebuffer,
    pub back: Vec<u32>,
    pub w: usize,
    pub h: usize,
    pub scale: usize,
}
static SCREEN: Global<Screen> = Global::new();

pub fn init(fb: Framebuffer) {
    let scale = if fb.width >= 3000 { 2 } else { 1 };
    let (w, h) = (fb.width / scale, fb.height / scale);
    SCREEN.set(Screen { fb, back: vec![0u32; w * h], w, h, scale });
}
pub fn screen() -> &'static mut Screen {
    SCREEN.get()
}
pub fn size() -> (i32, i32) {
    let s = SCREEN.get();
    (s.w as i32, s.h as i32)
}

pub fn canvas() -> Canvas {
    let s = SCREEN.get();
    Canvas::new(s.back.as_mut_ptr(), s.w, s.w, s.h)
}

pub fn present() {
    let s = SCREEN.get();
    unsafe {
        let swap = s.fb.red_pos == 0 && s.fb.blue_pos == 16;
        let sc = s.scale;
        if s.fb.bpp == 24 {
            let base = s.fb.addr as *mut u8;
            for y in 0..s.h {
                let row = base.add(y * sc * s.fb.pitch);
                for x in 0..s.w {
                    let mut p = *s.back.get_unchecked(y * s.w + x);
                    if swap {
                        p = (p & 0xFF00FF00) | ((p & 0xFF) << 16) | ((p >> 16) & 0xFF);
                    }
                    for k in 0..sc {
                        let o = row.add((x * sc + k) * 3);
                        *o = p as u8;
                        *o.add(1) = (p >> 8) as u8;
                        *o.add(2) = (p >> 16) as u8;
                    }
                }
                for k in 1..sc {
                    core::ptr::copy_nonoverlapping(row, base.add((y * sc + k) * s.fb.pitch), s.w * sc * 3);
                }
            }
            return;
        }
        let dst = s.fb.addr as *mut u32;
        let pitch = s.fb.pitch / 4;
        if sc == 1 && !swap {
            let src = s.back.as_ptr();
            if pitch == s.w {
                core::ptr::copy_nonoverlapping(src, dst, s.w * s.h);
            } else {
                for y in 0..s.h {
                    core::ptr::copy_nonoverlapping(src.add(y * s.w), dst.add(y * pitch), s.w);
                }
            }
            return;
        }
        for y in 0..s.h {
            let row = dst.add(y * sc * pitch);
            for x in 0..s.w {
                let mut p = *s.back.get_unchecked(y * s.w + x);
                if swap {
                    p = (p & 0xFF00FF00) | ((p & 0xFF) << 16) | ((p >> 16) & 0xFF);
                }
                for k in 0..sc {
                    *row.add(x * sc + k) = p;
                }
            }
            for k in 1..sc {
                core::ptr::copy_nonoverlapping(row, dst.add((y * sc + k) * pitch), s.w * sc);
            }
        }
    }
}

#[derive(Clone, Copy)]
pub struct Canvas {
    buf: *mut u32,
    stride: usize,
    ox: i32,
    oy: i32,
    clip: Rect,
    pub w: i32,
    pub h: i32,
}

impl Canvas {
    pub fn new(buf: *mut u32, stride: usize, w: usize, h: usize) -> Canvas {
        Canvas { buf, stride, ox: 0, oy: 0, clip: Rect::new(0, 0, w as i32, h as i32), w: w as i32, h: h as i32 }
    }

    pub fn sub(&self, x: i32, y: i32, w: i32, h: i32) -> Canvas {
        let abs = Rect::new(self.ox + x, self.oy + y, w, h);
        Canvas { buf: self.buf, stride: self.stride, ox: abs.x, oy: abs.y, clip: abs.intersect(&self.clip), w, h }
    }

    pub fn clipped(&self, x: i32, y: i32, w: i32, h: i32) -> Canvas {
        let mut c = *self;
        c.clip = Rect::new(self.ox + x, self.oy + y, w, h).intersect(&self.clip);
        c
    }

    #[inline]
    fn put(&self, ax: i32, ay: i32, c: u32) {
        if self.clip.contains(ax, ay) {
            unsafe { *self.buf.add(ay as usize * self.stride + ax as usize) = c }
        }
    }
    #[inline]
    fn put_blend(&self, ax: i32, ay: i32, c: u32, a: u32) {
        if a == 0 {
            return;
        }
        if self.clip.contains(ax, ay) {
            unsafe {
                let p = self.buf.add(ay as usize * self.stride + ax as usize);
                *p = blend(*p, c, a);
            }
        }
    }

    pub fn pixel(&self, x: i32, y: i32, c: u32) {
        self.put(self.ox + x, self.oy + y, c);
    }
    pub fn pixel_a(&self, x: i32, y: i32, c: u32, a: u32) {
        self.put_blend(self.ox + x, self.oy + y, c, a);
    }
    pub fn get(&self, x: i32, y: i32) -> u32 {
        let (ax, ay) = (self.ox + x, self.oy + y);
        if self.clip.contains(ax, ay) {
            unsafe { *self.buf.add(ay as usize * self.stride + ax as usize) }
        } else {
            0
        }
    }

    fn span(&self, x: i32, y: i32, w: i32) -> Option<(i32, i32, i32)> {
        let ay = self.oy + y;
        if ay < self.clip.y || ay >= self.clip.y + self.clip.h {
            return None;
        }
        let x0 = (self.ox + x).max(self.clip.x);
        let x1 = (self.ox + x + w).min(self.clip.x + self.clip.w);
        if x1 <= x0 { None } else { Some((x0, x1, ay)) }
    }

    pub fn hspan(&self, x: i32, y: i32, w: i32, c: u32, a: u32) {
        if let Some((x0, x1, ay)) = self.span(x, y, w) {
            unsafe {
                let row = self.buf.add(ay as usize * self.stride);
                if a >= 255 {
                    core::slice::from_raw_parts_mut(row.add(x0 as usize), (x1 - x0) as usize).fill(c);
                } else {
                    for ax in x0..x1 {
                        let p = row.add(ax as usize);
                        *p = blend(*p, c, a);
                    }
                }
            }
        }
    }

    pub fn fill(&self, c: u32) {
        self.fill_rect(0, 0, self.w, self.h, c);
    }
    pub fn fill_rect(&self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        for j in 0..h {
            self.hspan(x, y + j, w, c, 255);
        }
    }
    pub fn blend_rect(&self, x: i32, y: i32, w: i32, h: i32, c: u32, a: u32) {
        for j in 0..h {
            self.hspan(x, y + j, w, c, a);
        }
    }
    pub fn vgrad(&self, x: i32, y: i32, w: i32, h: i32, c1: u32, c2: u32) {
        for j in 0..h {
            let t = if h > 1 { (j * 255 / (h - 1)) as u32 } else { 0 };
            self.hspan(x, y + j, w, lerp(c1, c2, t), 255);
        }
    }
    pub fn vline(&self, x: i32, y: i32, h: i32, c: u32, a: u32) {
        for j in 0..h {
            self.pixel_a(x, y + j, c, a);
        }
    }
    pub fn rect_outline(&self, x: i32, y: i32, w: i32, h: i32, c: u32, a: u32) {
        self.hspan(x, y, w, c, a);
        self.hspan(x, y + h - 1, w, c, a);
        self.vline(x, y + 1, h - 2, c, a);
        self.vline(x + w - 1, y + 1, h - 2, c, a);
    }

    pub fn rr_cov(px: i32, py: i32, w: i32, h: i32, r: i32) -> u32 {
        if px < 0 || py < 0 || px >= w || py >= h {
            return 0;
        }
        if r <= 0 {
            return 255;
        }
        let cx = if px < r { r } else if px >= w - r { w - r } else { return 255 };
        let cy = if py < r { r } else if py >= h - r { h - r } else { return 255 };
        let (cx8, cy8, r8) = (cx * 8, cy * 8, r * 8);
        let mut n = 0;
        for sy in 0..4 {
            for sx in 0..4 {
                let dx = px * 8 + sx * 2 + 1 - cx8;
                let dy = py * 8 + sy * 2 + 1 - cy8;
                if dx * dx + dy * dy <= r8 * r8 {
                    n += 1;
                }
            }
        }
        n * 255 / 16
    }

    pub fn fill_round(&self, x: i32, y: i32, w: i32, h: i32, r: i32, c: u32, a: u32) {
        self.fill_round_vgrad(x, y, w, h, r, c, c, a);
    }

    pub fn fill_round_vgrad(&self, x: i32, y: i32, w: i32, h: i32, r: i32, c1: u32, c2: u32, a: u32) {
        let r = r.min(w / 2).min(h / 2).max(0);
        for j in 0..h {
            let c = if c1 == c2 { c1 } else { lerp(c1, c2, (j * 255 / (h - 1).max(1)) as u32) };
            if j >= r && j < h - r {
                self.hspan(x, y + j, w, c, a);
            } else {
                for i in 0..r {
                    let cov = Self::rr_cov(i, j, w, h, r) * a / 255;
                    self.pixel_a(x + i, y + j, c, cov);
                    let cov = Self::rr_cov(w - 1 - i, j, w, h, r) * a / 255;
                    self.pixel_a(x + w - 1 - i, y + j, c, cov);
                }
                self.hspan(x + r, y + j, w - 2 * r, c, a);
            }
        }
    }

    pub fn ring_round(&self, x: i32, y: i32, w: i32, h: i32, r: i32, c: u32, a: u32) {
        let r = r.min(w / 2).min(h / 2).max(0);
        self.hspan(x + r, y, w - 2 * r, c, a);
        self.hspan(x + r, y + h - 1, w - 2 * r, c, a);
        for j in r..h - r {
            self.pixel_a(x, y + j, c, a);
            self.pixel_a(x + w - 1, y + j, c, a);
        }
        for j in 0..r.max(1) {
            for i in 0..r {
                for &(qx, qy, ox_, oy_) in &[(i, j, i, j), (w - 1 - i, j, w - 1 - i, j), (i, h - 1 - j, i, h - 1 - j), (w - 1 - i, h - 1 - j, w - 1 - i, h - 1 - j)] {
                    let outer = Self::rr_cov(qx, qy, w, h, r);
                    let inner = Self::rr_cov(qx - 1, qy - 1, w - 2, h - 2, (r - 1).max(0));
                    let cov = outer.saturating_sub(inner) * a / 255;
                    self.pixel_a(x + ox_, y + oy_, c, cov);
                }
            }
        }
    }

    pub fn circle(&self, cx: i32, cy: i32, r: i32, c: u32, a: u32) {
        self.fill_round(cx - r, cy - r, r * 2, r * 2, r, c, a);
    }

    pub fn shadow(&self, x: i32, y: i32, w: i32, h: i32, r: i32, spread: i32, max_a: u32, yoff: i32) {
        for i in (1..=spread).rev() {
            let t = (spread - i + 1) as u32;
            let a = max_a * t * t / (spread * spread) as u32;
            self.ring_round(x - i, y - i + yoff, w + 2 * i, h + 2 * i, r + i, 0x000000, a);
        }
    }

    pub fn line(&self, x0: i32, y0: i32, x1: i32, y1: i32, c: u32, a: u32) {
        let (mut x, mut y) = (x0, y0);
        let dx = (x1 - x0).abs();
        let dy = -(y1 - y0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;
        loop {
            self.pixel_a(x, y, c, a);
            if x == x1 && y == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x += sx;
            }
            if e2 <= dx {
                err += dx;
                y += sy;
            }
        }
    }

    pub fn thick_line(&self, x0: i32, y0: i32, x1: i32, y1: i32, t: i32, c: u32) {
        let (mut x, mut y) = (x0, y0);
        let dx = (x1 - x0).abs();
        let dy = -(y1 - y0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;
        loop {
            self.circle(x, y, t, c, 255);
            if x == x1 && y == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x += sx;
            }
            if e2 <= dx {
                err += dx;
                y += sy;
            }
        }
    }

    pub fn triangle(&self, p0: (i32, i32), p1: (i32, i32), p2: (i32, i32), c: u32) {
        let miny = p0.1.min(p1.1).min(p2.1);
        let maxy = p0.1.max(p1.1).max(p2.1);
        for y in miny..=maxy {
            let mut lo = i32::MAX;
            let mut hi = i32::MIN;
            for &(a, b) in &[(p0, p1), (p1, p2), (p2, p0)] {
                if (a.1 <= y && b.1 > y) || (b.1 <= y && a.1 > y) {
                    let x = a.0 + (y - a.1) * (b.0 - a.0) / (b.1 - a.1);
                    lo = lo.min(x);
                    hi = hi.max(x);
                }
            }
            if lo <= hi {
                self.hspan(lo, y, hi - lo + 1, c, 255);
            }
        }
    }

    pub fn blit(&self, x: i32, y: i32, src: &[u32], sw: i32, sh: i32) {
        for j in 0..sh {
            let ay = self.oy + y + j;
            if ay < self.clip.y || ay >= self.clip.y + self.clip.h {
                continue;
            }
            let x0 = (self.ox + x).max(self.clip.x);
            let x1 = (self.ox + x + sw).min(self.clip.x + self.clip.w);
            if x1 <= x0 {
                continue;
            }
            let so = (j * sw + (x0 - self.ox - x)) as usize;
            unsafe {
                core::ptr::copy_nonoverlapping(
                    src.as_ptr().add(so),
                    self.buf.add(ay as usize * self.stride + x0 as usize),
                    (x1 - x0) as usize,
                );
            }
        }
    }

    pub fn mask(&self, x: i32, y: i32, w: i32, h: i32, m: &[u8], c: u32, a: u32) {
        let (ax, ay) = (self.ox + x, self.oy + y);
        if ax + w <= self.clip.x || ax >= self.clip.x + self.clip.w || ay + h <= self.clip.y || ay >= self.clip.y + self.clip.h {
            return;
        }
        for j in 0..h {
            let py = ay + j;
            if py < self.clip.y || py >= self.clip.y + self.clip.h {
                continue;
            }
            let row = unsafe { self.buf.add(py as usize * self.stride) };
            for i in 0..w {
                let px = ax + i;
                if px < self.clip.x || px >= self.clip.x + self.clip.w {
                    continue;
                }
                let cov = m[(j * w + i) as usize] as u32;
                if cov == 0 {
                    continue;
                }
                let aa = if a >= 255 { cov } else { cov * a / 255 };
                unsafe {
                    let p = row.add(px as usize);
                    *p = blend(*p, c, aa);
                }
            }
        }
    }

    pub fn text(&self, x: i32, y: i32, s: &str, c: u32) -> i32 {
        font::draw(self, x, y, s, font::Face::Sans, font::UI, c, 255)
    }
    pub fn text_a(&self, x: i32, y: i32, s: &str, c: u32, a: u32) -> i32 {
        font::draw(self, x, y, s, font::Face::Sans, font::UI, c, a)
    }
    pub fn text_bold(&self, x: i32, y: i32, s: &str, c: u32) -> i32 {
        font::draw(self, x, y, s, font::Face::Bold, font::UI, c, 255)
    }
    pub fn text_small(&self, x: i32, y: i32, s: &str, c: u32) -> i32 {
        font::draw(self, x, y, s, font::Face::Sans, font::SMALL, c, 255)
    }
    pub fn text_sz(&self, x: i32, y: i32, s: &str, c: u32, size: u16, bold: bool) -> i32 {
        font::draw(self, x, y, s, if bold { font::Face::Bold } else { font::Face::Sans }, size, c, 255)
    }
    pub fn text_mono(&self, x: i32, y: i32, s: &str, c: u32) -> i32 {
        font::draw(self, x, y, s, font::Face::Mono, font::MONO, c, 255)
    }
    pub fn text_center_y(&self, x: i32, y: i32, h: i32, s: &str, c: u32) -> i32 {
        let lh = font::line_height(font::Face::Sans, font::UI);
        self.text(x, y + (h - lh) / 2, s, c)
    }
}

pub fn text_width(s: &str) -> i32 {
    font::width(font::Face::Sans, font::UI, s)
}
pub fn text_width_b(s: &str) -> i32 {
    font::width(font::Face::Bold, font::UI, s)
}
pub fn text_width_sz(s: &str, size: u16, bold: bool) -> i32 {
    font::width(if bold { font::Face::Bold } else { font::Face::Sans }, size, s)
}
pub fn line_h() -> i32 {
    font::line_height(font::Face::Sans, font::UI)
}

pub fn raw_screen_canvas() -> Option<Canvas> {
    if !SCREEN.is_set() || SCREEN.get().fb.bpp != 32 {
        return None;
    }
    let s = SCREEN.get();
    Some(Canvas::new(s.fb.addr as *mut u32, s.fb.pitch / 4, s.fb.width, s.fb.height))
}
