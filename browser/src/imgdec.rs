use alloc::vec::Vec;
use zune_core::bytestream::ZCursor;
use zune_core::colorspace::ColorSpace;
use zune_core::options::DecoderOptions;

pub struct Bitmap {
    pub w: i32,
    pub h: i32,
    pub px: Vec<u32>,
}

const MAX_PIXELS: usize = 16_000_000;
pub const MAX_W: usize = 900;

fn looks_svg(b: &[u8]) -> bool {
    b[..b.len().min(2048)].windows(4).any(|w| w == b"<svg")
}

pub fn decode(bytes: &[u8], bg: u32) -> Option<Bitmap> {
    let (w, h, rgba): (usize, usize, Vec<u8>) = if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        let opts = DecoderOptions::default().png_set_strip_to_8bit(true);
        let mut d = zune_png::PngDecoder::new_with_options(ZCursor::new(bytes), opts);
        d.decode_headers().ok()?;
        let (w, h) = d.dimensions()?;
        if w * h > MAX_PIXELS {
            return None;
        }
        let cs = d.colorspace()?;
        let raw = d.decode_raw().ok()?;
        let mut out = Vec::with_capacity(w * h * 4);
        match cs {
            ColorSpace::RGBA => out = raw,
            ColorSpace::RGB => raw.chunks_exact(3).for_each(|p| out.extend_from_slice(&[p[0], p[1], p[2], 255])),
            ColorSpace::Luma => raw.iter().for_each(|&g| out.extend_from_slice(&[g, g, g, 255])),
            ColorSpace::LumaA => raw.chunks_exact(2).for_each(|p| out.extend_from_slice(&[p[0], p[0], p[0], p[1]])),
            _ => return None,
        }
        (w, h, out)
    } else if bytes.starts_with(&[0xFF, 0xD8]) {
        let opts = DecoderOptions::default().jpeg_set_out_colorspace(ColorSpace::RGB);
        let mut d = zune_jpeg::JpegDecoder::new_with_options(ZCursor::new(bytes), opts);
        d.decode_headers().ok()?;
        let (w, h) = d.dimensions()?;
        if w * h > MAX_PIXELS {
            return None;
        }
        let raw = d.decode().ok()?;
        if raw.len() < w * h * 3 {
            return None;
        }
        let mut out = Vec::with_capacity(w * h * 4);
        raw.chunks_exact(3).for_each(|p| out.extend_from_slice(&[p[0], p[1], p[2], 255]));
        (w, h, out)
    } else if bytes.starts_with(b"GIF8") {
        crate::gif::decode(bytes)?
    } else if bytes.len() > 12 && bytes.starts_with(b"RIFF") && &bytes[8..12] == b"WEBP" {
        crate::webp::decode(bytes)?
    } else if looks_svg(bytes) {
        crate::svg::render(bytes, MAX_W)?
    } else {
        return None;
    };
    if w == 0 || h == 0 || rgba.len() < w * h * 4 {
        return None;
    }
    let (tw, th) = if w > MAX_W { (MAX_W, (h * MAX_W / w).max(1)) } else { (w, h) };
    let (br, bgc, bb) = (((bg >> 16) & 255) as u32, ((bg >> 8) & 255) as u32, (bg & 255) as u32);
    let mut px = Vec::with_capacity(tw * th);
    for ty in 0..th {
        let y0 = ty * h / th;
        let y1 = (((ty + 1) * h / th).max(y0 + 1)).min(h);
        for tx in 0..tw {
            let x0 = tx * w / tw;
            let x1 = (((tx + 1) * w / tw).max(x0 + 1)).min(w);
            let (mut r, mut g, mut b, mut n) = (0u32, 0u32, 0u32, 0u32);
            for sy in y0..y1 {
                for sx in x0..x1 {
                    let p = &rgba[(sy * w + sx) * 4..];
                    let a = p[3] as u32;
                    r += (p[0] as u32 * a + br * (255 - a)) / 255;
                    g += (p[1] as u32 * a + bgc * (255 - a)) / 255;
                    b += (p[2] as u32 * a + bb * (255 - a)) / 255;
                    n += 1;
                }
            }
            px.push((r / n) << 16 | (g / n) << 8 | (b / n));
        }
    }
    Some(Bitmap { w: tw as i32, h: th as i32, px })
}
