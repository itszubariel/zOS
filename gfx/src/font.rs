use super::Canvas;
use kernel::util::Global;
use alloc::vec::Vec;
use fontdue::{Font, FontSettings};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Face {
    Sans,
    Bold,
    Mono,
}

pub const UI: u16 = 14;
pub const SMALL: u16 = 12;
pub const MONO: u16 = 15;
pub const CW: i32 = 9;
pub const CH: i32 = 19;

struct Glyph {
    w: i32,
    h: i32,
    xmin: i32,
    ymin: i32,
    adv: f32,
    bmp: Vec<u8>,
}

struct Cache {
    face: Face,
    size: u16,
    ascent: i32,
    line: i32,
    glyphs: Vec<Option<Glyph>>,
}

struct Fonts {
    sans: Font,
    bold: Font,
    mono: Font,
    caches: Vec<Cache>,
}

static FONTS: Global<Fonts> = Global::new();

pub fn init() {
    let load = |b: &'static [u8]| Font::from_bytes(b, FontSettings::default()).expect("font");
    FONTS.set(Fonts {
        sans: load(include_bytes!("fonts/LiberationSans-Regular.ttf")),
        bold: load(include_bytes!("fonts/LiberationSans-Bold.ttf")),
        mono: load(include_bytes!("fonts/LiberationMono-Regular.ttf")),
        caches: Vec::new(),
    });
}

impl Fonts {
    fn font(&self, f: Face) -> &Font {
        match f {
            Face::Sans => &self.sans,
            Face::Bold => &self.bold,
            Face::Mono => &self.mono,
        }
    }
    fn cache(&mut self, face: Face, size: u16) -> usize {
        if let Some(i) = self.caches.iter().position(|c| c.face == face && c.size == size) {
            return i;
        }
        let (asc, line) = match self.font(face).horizontal_line_metrics(size as f32) {
            Some(m) => (m.ascent as i32 + 1, (m.new_line_size as i32 + 1).max(size as i32 + 2)),
            None => (size as i32, size as i32 + 4),
        };
        let mut glyphs = Vec::with_capacity(96);
        glyphs.resize_with(96, || None);
        self.caches.push(Cache { face, size, ascent: asc, line, glyphs });
        self.caches.len() - 1
    }
    fn glyph(&mut self, ci: usize, ch: u8) -> &Glyph {
        let idx = if (32..127).contains(&ch) { ch - 32 } else { b'?' - 32 } as usize;
        if self.caches[ci].glyphs[idx].is_none() {
            let (face, size) = (self.caches[ci].face, self.caches[ci].size);
            let c = (idx as u8 + 32) as char;
            let (m, bmp) = self.font(face).rasterize(c, size as f32);
            self.caches[ci].glyphs[idx] = Some(Glyph {
                w: m.width as i32,
                h: m.height as i32,
                xmin: m.xmin,
                ymin: m.ymin,
                adv: m.advance_width,
                bmp,
            });
        }
        self.caches[ci].glyphs[idx].as_ref().unwrap()
    }
}

pub fn ascent(face: Face, size: u16) -> i32 {
    let f = FONTS.get();
    let ci = f.cache(face, size);
    f.caches[ci].ascent
}
pub fn line_height(face: Face, size: u16) -> i32 {
    let f = FONTS.get();
    let ci = f.cache(face, size);
    f.caches[ci].line
}

pub fn width(face: Face, size: u16, s: &str) -> i32 {
    if face == Face::Mono {
        return s.len() as i32 * CW;
    }
    let f = FONTS.get();
    let ci = f.cache(face, size);
    let mut pen = 0.0f32;
    for b in s.bytes() {
        pen += f.glyph(ci, b).adv;
    }
    (pen + 0.5) as i32
}

pub fn draw(c: &Canvas, x: i32, y: i32, s: &str, face: Face, size: u16, color: u32, alpha: u32) -> i32 {
    let f = FONTS.get();
    let ci = f.cache(face, size);
    let base = y + f.caches[ci].ascent;
    let mut pen = 0.0f32;
    for b in s.bytes() {
        let g = f.glyph(ci, b);
        let gx = if face == Face::Mono { x + (pen as i32) } else { x + (pen + 0.5) as i32 };
        if g.w > 0 {
            let off = if face == Face::Mono { (CW as f32 - g.adv) as i32 / 2 } else { 0 };
            c.mask(gx + g.xmin + off, base - g.h - g.ymin, g.w, g.h, &g.bmp, color, alpha);
        }
        pen += if face == Face::Mono { CW as f32 } else { g.adv };
    }
    (pen + 0.5) as i32
}
