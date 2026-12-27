use super::exfat;
use super::fat32::{self, Vol};
use crate::drivers::block;
use alloc::string::String;
use alloc::vec::Vec;

pub struct Mount {
    pub name: String,
    pub disk: usize,
    pub vol: Volume,
}

pub enum Volume {
    Fat(Vol),
    Ex(exfat::Vol),
}

macro_rules! dispatch {
    ($self:ident, $v:ident => $e:expr) => {
        match $self {
            Volume::Fat($v) => $e,
            Volume::Ex($v) => $e,
        }
    };
}

impl Volume {
    pub fn stat(&mut self, p: &str) -> Option<(bool, usize)> {
        dispatch!(self, v => v.stat(p))
    }
    pub fn list(&mut self, p: &str) -> Option<Vec<(String, bool, usize)>> {
        dispatch!(self, v => v.list(p))
    }
    pub fn read(&mut self, p: &str) -> Option<Vec<u8>> {
        dispatch!(self, v => v.read(p))
    }
    pub fn write(&mut self, p: &str, d: &[u8]) -> Result<(), &'static str> {
        dispatch!(self, v => v.write(p, d))
    }
    pub fn mkdir(&mut self, p: &str) -> Result<(), &'static str> {
        dispatch!(self, v => v.mkdir(p))
    }
    pub fn remove(&mut self, p: &str) -> Result<(), &'static str> {
        dispatch!(self, v => v.remove(p))
    }
    pub fn rename(&mut self, a: &str, b: &str) -> Result<(), &'static str> {
        dispatch!(self, v => v.rename(a, b))
    }
    pub fn free_clusters(&mut self) -> u32 {
        dispatch!(self, v => v.free_clusters())
    }
    pub fn clusters(&self) -> u32 {
        dispatch!(self, v => v.clusters)
    }
    pub fn total_bytes(&self) -> u64 {
        dispatch!(self, v => v.total_bytes())
    }
    pub fn kind(&self) -> &'static str {
        dispatch!(self, v => v.kind())
    }
    pub fn label(&self) -> &str {
        dispatch!(self, v => v.label.as_str())
    }
}

pub struct Part {
    pub name: String,
    pub disk: usize,
    pub start: u64,
    pub sectors: u64,
    pub kind: &'static str,
    pub mounted: bool,
}

static mut MOUNTS: Vec<Mount> = Vec::new();
static mut PARTS: Vec<Part> = Vec::new();

pub fn mounts() -> &'static mut Vec<Mount> {
    unsafe { &mut *(&raw mut MOUNTS) }
}

pub fn parts() -> &'static [Part] {
    unsafe { &*(&raw const PARTS) }
}

const BASIC_DATA: [u8; 16] = [0xA2, 0xA0, 0xD0, 0xEB, 0xE5, 0xB9, 0x33, 0x44, 0x87, 0xC0, 0x68, 0xB6, 0xB7, 0x26, 0x99, 0xC7];

fn le32(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}
fn le64(b: &[u8], o: usize) -> u64 {
    le32(b, o) as u64 | (le32(b, o + 4) as u64) << 32
}

fn sub_name(disk: &str, n: usize) -> String {
    if disk.ends_with(|c: char| c.is_ascii_digit()) { alloc::format!("{}p{}", disk, n) } else { alloc::format!("{}{}", disk, n) }
}

fn found(list: &mut Vec<(String, u64, u64)>, name: String, start: u64, sectors: u64) {
    list.push((name, start, sectors));
}

fn partitions(disk: usize, dname: &str, total: u64) -> Vec<(String, u64, u64)> {
    let mut out = Vec::new();
    let mut s0 = [0u8; 512];
    if !block::read(disk, 0, &mut s0) {
        return out;
    }
    if fat32::is_fat32(&s0) || fat32::is_fat16(&s0) || exfat::is_exfat(&s0) {
        found(&mut out, dname.into(), 0, total);
        return out;
    }
    if s0[510] != 0x55 || s0[511] != 0xAA {
        return out;
    }
    let mut gpt = false;
    for i in 0..4 {
        let e = &s0[446 + i * 16..446 + i * 16 + 16];
        let ty = e[4];
        let (start, count) = (le32(e, 8) as u64, le32(e, 12) as u64);
        if ty == 0xEE {
            gpt = true;
        } else if ty != 0 && ty != 0x05 && ty != 0x0F && count > 0 {
            found(&mut out, sub_name(dname, i + 1), start, count);
        }
    }
    if gpt {
        out.clear();
        let mut h = [0u8; 512];
        if block::read(disk, 1, &mut h) && &h[0..8] == b"EFI PART" {
            let lba = le64(&h, 72);
            let n = le32(&h, 80).min(128) as usize;
            let size = le32(&h, 84) as usize;
            if size >= 128 && size <= 512 {
                let per = 512 / size;
                let mut sec = [0u8; 512];
                for i in 0..n {
                    if i % per == 0 && !block::read(disk, lba + (i / per) as u64, &mut sec) {
                        break;
                    }
                    let e = &sec[(i % per) * size..(i % per) * size + size];
                    if e[0..16].iter().all(|b| *b == 0) {
                        continue;
                    }
                    let (first, last) = (le64(e, 32), le64(e, 40));
                    if e[0..16] == BASIC_DATA && last >= first {
                        found(&mut out, sub_name(dname, i + 1), first, last - first + 1);
                    }
                }
            }
        }
    }
    out
}

pub fn scan() -> usize {
    mounts().clear();
    unsafe { (*(&raw mut PARTS)).clear() };
    for (di, d) in block::disks().iter().enumerate() {
        for (name, start, sectors) in partitions(di, &d.name, d.sectors) {
            let mut b = [0u8; 512];
            let ok = block::read(di, start, &mut b);
            let kind = if ok && fat32::is_fat32(&b) { "FAT32" } else if ok && fat32::is_fat16(&b) { "FAT16" } else if ok && &b[3..11] == b"NTFS    " { "NTFS" } else if ok && &b[3..11] == b"EXFAT   " { "exFAT" } else { "unknown" };
            let mut mounted = false;
            if kind == "FAT32" || kind == "FAT16" {
                if let Ok(vol) = Vol::mount(di, start, sectors) {
                    mounts().push(Mount { name: name.clone(), disk: di, vol: Volume::Fat(vol) });
                    mounted = true;
                }
            } else if kind == "exFAT" {
                if let Ok(vol) = exfat::Vol::mount(di, start, sectors) {
                    mounts().push(Mount { name: name.clone(), disk: di, vol: Volume::Ex(vol) });
                    mounted = true;
                }
            }
            unsafe { (*(&raw mut PARTS)).push(Part { name, disk: di, start, sectors, kind, mounted }) };
        }
    }
    mounts().len()
}

pub fn route(path: &str) -> Option<(usize, String)> {
    let rest = path.strip_prefix("/mnt/")?;
    let (name, sub) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };
    let idx = mounts().iter().position(|m| m.name == name)?;
    Some((idx, sub.into()))
}
