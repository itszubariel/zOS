use crate::drivers::{block, rtc};
use alloc::string::String;
use alloc::vec::Vec;

type R<T> = Result<T, &'static str>;

const EOC: u32 = 0xFFFF_FFFF;
const MAX_BITMAP: usize = 16 * 1024 * 1024;
pub const MAX_READ: usize = 48 * 1024 * 1024;
const ATTR_DIR: u16 = 0x10;

pub struct Vol {
    disk: usize,
    start: u64,
    pub total_sectors: u64,
    spc_shift: u32,
    fat_off: u64,
    heap_off: u64,
    pub clusters: u32,
    root: u32,
    bitmap_first: u32,
    bitmap_len: usize,
    bitmap: Vec<u8>,
    dirty: Option<(usize, usize)>,
    upcase: Vec<u16>,
    pub label: String,
    hint: u32,
    free_count: Option<u32>,
}

#[derive(Clone, Copy)]
struct Place {
    first: u32,
    nochain: bool,
    len: u64,
}

#[derive(Clone)]
struct Ent {
    name: String,
    attr: u16,
    first: u32,
    size: u64,
    nochain: bool,
    parent: Place,
    pos: usize,
    count: usize,
}

impl Ent {
    fn is_dir(&self) -> bool {
        self.attr & ATTR_DIR != 0
    }
    fn place(&self) -> Place {
        Place { first: self.first, nochain: self.nochain, len: self.size }
    }
}

fn le16(b: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([b[o], b[o + 1]])
}
fn le32(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}
fn le64(b: &[u8], o: usize) -> u64 {
    le32(b, o) as u64 | (le32(b, o + 4) as u64) << 32
}

pub fn is_exfat(sec: &[u8]) -> bool {
    sec.len() >= 512 && &sec[3..11] == b"EXFAT   " && sec[510] == 0x55 && sec[511] == 0xAA && sec[108] == 9 && sec[104..106] == [0, 1][..] && sec[110] == 1
}

fn rot16(v: u16) -> u16 {
    (v << 15) | (v >> 1)
}

fn stamp() -> u32 {
    let (date, time) = {
        let t = rtc::now();
        let year = (t.year as i32 - 1980).clamp(0, 127) as u16;
        let d = (year << 9) | ((t.month as u16) << 5) | t.day as u16;
        let tm = ((t.hour as u16) << 11) | ((t.min as u16) << 5) | (t.sec as u16 / 2);
        (d, tm)
    };
    (date as u32) << 16 | time as u32
}

fn valid_name(n: &str) -> bool {
    let u = n.encode_utf16().count();
    !n.is_empty() && u <= 255 && n != "." && n != ".." && !n.chars().any(|c| (c as u32) < 32 || "\\/:*?\"<>|".contains(c))
}

