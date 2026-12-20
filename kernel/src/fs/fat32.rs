use crate::drivers::{block, rtc};
use alloc::string::String;
use alloc::vec::Vec;

const EOC: u32 = 0x0FFF_FFFF;
const ATTR_DIR: u8 = 0x10;
const ATTR_LFN: u8 = 0x0F;
const ATTR_VOLUME: u8 = 0x08;
pub const MAX_READ: usize = 48 * 1024 * 1024;

type R<T> = Result<T, &'static str>;

pub struct Vol {
    disk: usize,
    start: u64,
    pub total_sectors: u64,
    spc: u32,
    reserved: u32,
    nfats: u32,
    fat_sectors: u32,
    root: u32,
    data_start: u64,
    pub clusters: u32,
    mirror: bool,
    active_fat: u32,
    fsinfo: u32,
    pub label: String,
    fat_cache: Option<(u32, [u8; 512])>,
    free_hint: u32,
    free_count: Option<u32>,
    fsinfo_changed: bool,
}

#[derive(Clone)]
struct Ent {
    name: String,
    short: [u8; 11],
    attr: u8,
    cluster: u32,
    size: u32,
    off: usize,
    lfn_off: usize,
}

impl Ent {
    fn is_dir(&self) -> bool {
        self.attr & ATTR_DIR != 0
    }
}

fn le16(b: &[u8], o: usize) -> u32 {
    u16::from_le_bytes([b[o], b[o + 1]]) as u32
}
fn le32(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

pub fn is_fat32(sec: &[u8]) -> bool {
    sec.len() >= 512
        && sec[510] == 0x55
        && sec[511] == 0xAA
        && le16(sec, 11) == 512
        && sec[13] != 0
        && sec[13].is_power_of_two()
        && le16(sec, 14) != 0
        && sec[16] != 0
        && le16(sec, 17) == 0
        && le16(sec, 22) == 0
        && le32(sec, 36) != 0
        && le32(sec, 44) >= 2
}

fn checksum(short: &[u8; 11]) -> u8 {
    let mut s = 0u8;
    for &b in short {
        s = (s >> 1).wrapping_add((s & 1) << 7).wrapping_add(b);
    }
    s
}

fn fold(s: &str) -> String {
    s.chars().flat_map(|c| c.to_lowercase()).collect()
}

fn valid_name(n: &str) -> bool {
    !n.is_empty() && n.chars().count() <= 255 && n != "." && n != ".." && !n.ends_with(' ') && !n.ends_with('.') && !n.starts_with(' ') && !n.chars().any(|c| (c as u32) < 32 || "\\/:*?\"<>|".contains(c))
}

fn short_char_ok(c: char) -> bool {
    c.is_ascii_alphanumeric() || "$%'-_@~`!(){}^#&".contains(c)
}

fn dos_stamp() -> (u16, u16) {
    let n = rtc::now();
    let year = n.year.clamp(1980, 2107);
    let date = ((year - 1980) << 9) | ((n.month.clamp(1, 12) as u16) << 5) | n.day.clamp(1, 31) as u16;
    let time = ((n.hour as u16) << 11) | ((n.min as u16) << 5) | (n.sec as u16 / 2);
    (date, time)
}

impl Vol {
    pub fn mount(disk: usize, start: u64, sectors: u64) -> R<Vol> {
        let mut b = [0u8; 512];
        if !block::read(disk, start, &mut b) || !is_fat32(&b) {
            return Err("not FAT32");
        }
        let spc = b[13] as u32;
        let reserved = le16(&b, 14);
        let nfats = b[16] as u32;
        let fat_sectors = le32(&b, 36);
        let total = if le32(&b, 32) != 0 { le32(&b, 32) as u64 } else { sectors };
        let data_start = reserved as u64 + nfats as u64 * fat_sectors as u64;
        if total <= data_start {
            return Err("bad geometry");
        }
        let clusters = ((total - data_start) / spc as u64) as u32;
        if clusters < 65525 {
            return Err("not FAT32");
        }
        let flags = le16(&b, 40);
        let mut label = String::new();
        for &c in &b[71..82] {
            label.push(c as char);
        }
        let mut v = Vol {
            disk,
            start,
            total_sectors: total,
            spc,
            reserved,
            nfats,
            fat_sectors,
            root: le32(&b, 44),
            data_start,
            clusters,
            mirror: flags & 0x80 == 0,
            active_fat: flags & 0xF,
            fsinfo: le16(&b, 48),
            label: label.trim().into(),
            fat_cache: None,
            free_hint: 2,
            free_count: None,
            fsinfo_changed: false,
        };
        v.load_fsinfo();
        if let Some(l) = v.root_label() {
            v.label = l;
        }
        if v.label == "NO NAME" {
            v.label.clear();
        }
        Ok(v)
    }

    fn root_label(&mut self) -> Option<String> {
        let data = self.read_chain(self.root, usize::MAX).ok()?;
        for e in data.chunks(32) {
            if e.len() < 32 || e[0] == 0 {
                break;
            }
            if e[0] != 0xE5 && e[11] & 0x3F == ATTR_VOLUME {
                return Some(String::from_utf8_lossy(&e[0..11]).trim().into());
            }
        }
        None
    }

    fn rd(&self, rel: u64, buf: &mut [u8]) -> R<()> {
        if block::read(self.disk, self.start + rel, buf) { Ok(()) } else { Err("disk read error") }
    }
    fn wr(&self, rel: u64, buf: &[u8]) -> R<()> {
        if block::write(self.disk, self.start + rel, buf) { Ok(()) } else { Err("disk write error") }
    }

    fn cluster_bytes(&self) -> usize {
        self.spc as usize * 512
    }
    fn cluster_lba(&self, c: u32) -> u64 {
        self.data_start + (c as u64 - 2) * self.spc as u64
    }

    fn fat_sector(&mut self, idx: u32) -> R<&mut [u8; 512]> {
        if self.fat_cache.as_ref().map(|c| c.0) != Some(idx) {
            let mut b = [0u8; 512];
            let fat = if self.mirror { 0 } else { self.active_fat };
            self.rd(self.reserved as u64 + fat as u64 * self.fat_sectors as u64 + idx as u64, &mut b)?;
            self.fat_cache = Some((idx, b));
        }
        Ok(&mut self.fat_cache.as_mut().unwrap().1)
    }

    fn fat_get(&mut self, c: u32) -> R<u32> {
        let s = self.fat_sector(c / 128)?;
        let o = (c % 128) as usize * 4;
        Ok(le32(s, o) & 0x0FFF_FFFF)
    }

    fn fat_set(&mut self, c: u32, v: u32) -> R<()> {
        let idx = c / 128;
        let sec = {
            let s = self.fat_sector(idx)?;
            let o = (c % 128) as usize * 4;
            let old = le32(s, o);
            s[o..o + 4].copy_from_slice(&((old & 0xF000_0000) | (v & 0x0FFF_FFFF)).to_le_bytes());
            *s
        };
        if self.mirror {
            for f in 0..self.nfats {
                self.wr(self.reserved as u64 + f as u64 * self.fat_sectors as u64 + idx as u64, &sec)?;
            }
        } else {
            self.wr(self.reserved as u64 + self.active_fat as u64 * self.fat_sectors as u64 + idx as u64, &sec)?;
        }
        Ok(())
    }

    fn next(&mut self, c: u32) -> R<Option<u32>> {
        let v = self.fat_get(c)?;
        Ok(if (2..0x0FFF_FFF7).contains(&v) { Some(v) } else { None })
    }

    fn chain(&mut self, first: u32) -> R<Vec<u32>> {
        let mut v = Vec::new();
        let mut c = first;
        while c >= 2 && c < self.clusters + 2 {
            v.push(c);
            if v.len() as u32 > self.clusters {
                return Err("corrupt cluster chain");
            }
            match self.next(c)? {
                Some(n) => c = n,
                None => break,
            }
        }
        Ok(v)
    }

    fn read_chain(&mut self, first: u32, size: usize) -> R<Vec<u8>> {
        let chain = self.chain(first)?;
        let cb = self.cluster_bytes();
        let want = size.min(chain.len() * cb);
        let mut out = alloc::vec![0u8; chain.len() * cb];
        let mut i = 0;
        while i < chain.len() {
            let mut run = 1;
            while i + run < chain.len() && chain[i + run] == chain[i] + run as u32 && (run + 1) * cb <= 1024 * 1024 && (i + run) * cb < want {
                run += 1;
            }
            self.rd(self.cluster_lba(chain[i]), &mut out[i * cb..(i + run) * cb])?;
            i += run;
            if i * cb >= want {
                break;
            }
        }
        out.truncate(want);
        Ok(out)
    }

    fn alloc(&mut self, n: usize) -> R<Vec<u32>> {
        if n == 0 {
            return Ok(Vec::new());
        }
        let mut got = Vec::with_capacity(n);
        let total = self.clusters;
        let mut c = self.free_hint.max(2);
        let mut scanned = 0;
        while got.len() < n && scanned < total {
            if c >= total + 2 {
                c = 2;
            }
            if self.fat_get(c)? == 0 {
                got.push(c);
            }
            c += 1;
            scanned += 1;
        }
        if got.len() < n {
            return Err("disk full");
        }
        for w in 0..got.len() {
            let next = if w + 1 < got.len() { got[w + 1] } else { EOC };
            self.fat_set(got[w], next)?;
        }
        self.free_hint = c;
        if let Some(f) = self.free_count.as_mut() {
            *f = f.saturating_sub(n as u32);
        }
        self.fsinfo_changed = true;
        Ok(got)
    }

    fn free_chain(&mut self, first: u32) -> R<()> {
        if first < 2 {
            return Ok(());
        }
        for c in self.chain(first)? {
            self.fat_set(c, 0)?;
            if c < self.free_hint {
                self.free_hint = c;
            }
            if let Some(f) = self.free_count.as_mut() {
                *f += 1;
            }
            self.fsinfo_changed = true;
        }
        Ok(())
    }

    fn load_fsinfo(&mut self) {
        if self.fsinfo == 0 || self.fsinfo == 0xFFFF {
            return;
        }
        let mut b = [0u8; 512];
        if self.rd(self.fsinfo as u64, &mut b).is_err() || le32(&b, 0) != 0x4161_5252 || le32(&b, 484) != 0x6141_7272 {
            return;
        }
        let free = le32(&b, 488);
        let next = le32(&b, 492);
        if free <= self.clusters {
            self.free_count = Some(free);
        }
        if (2..self.clusters + 2).contains(&next) {
            self.free_hint = next;
        }
    }

    fn flush_fsinfo(&mut self) {
        if !self.fsinfo_changed {
            return;
        }
        self.fsinfo_changed = false;
        let Some(free) = self.free_count else { return };
        let mut b = [0u8; 512];
        if self.rd(self.fsinfo as u64, &mut b).is_err() || le32(&b, 0) != 0x4161_5252 {
            return;
        }
        b[488..492].copy_from_slice(&free.to_le_bytes());
        b[492..496].copy_from_slice(&self.free_hint.to_le_bytes());
        let _ = self.wr(self.fsinfo as u64, &b);
    }

    fn write_chain(&mut self, clusters: &[u32], data: &[u8]) -> R<()> {
        let cb = self.cluster_bytes();
        let mut i = 0;
        while i < clusters.len() {
            let mut run = 1;
            while i + run < clusters.len() && clusters[i + run] == clusters[i] + run as u32 && (run + 1) * cb <= 1024 * 1024 {
                run += 1;
            }
            let mut buf = alloc::vec![0u8; run * cb];
            let from = i * cb;
            let to = ((i + run) * cb).min(data.len());
            if from < to {
                buf[..to - from].copy_from_slice(&data[from..to]);
            }
            self.wr(self.cluster_lba(clusters[i]), &buf)?;
            i += run;
        }
        Ok(())
    }

    fn parse_dir(&self, data: &[u8]) -> Vec<Ent> {
        let mut out = Vec::new();
        let mut lfn: Vec<(u8, [u16; 13], u8)> = Vec::new();
        let mut lfn_start = 0usize;
        for (i, e) in data.chunks(32).enumerate() {
            if e.len() < 32 || e[0] == 0 {
                break;
            }
            let off = i * 32;
            if e[0] == 0xE5 {
                lfn.clear();
                continue;
            }
            if e[11] & 0x3F == ATTR_LFN {
                if e[0] & 0x40 != 0 {
                    lfn.clear();
                    lfn_start = off;
                }
                let mut ch = [0u16; 13];
                let mut k = 0;
                for r in [1..11usize, 14..26, 28..32] {
                    for p in r.step_by(2) {
                        ch[k] = u16::from_le_bytes([e[p], e[p + 1]]);
                        k += 1;
                    }
                }
                lfn.push((e[0] & 0x1F, ch, e[13]));
                continue;
            }
            if e[11] & ATTR_VOLUME != 0 {
                lfn.clear();
                continue;
            }
            let mut short = [0u8; 11];
            short.copy_from_slice(&e[0..11]);
            let name = if !lfn.is_empty() && lfn.iter().all(|l| l.2 == checksum(&short)) {
                lfn.sort_by_key(|l| l.0);
                let mut u: Vec<u16> = Vec::new();
                'outer: for l in &lfn {
                    for &c in &l.1 {
                        if c == 0 || c == 0xFFFF {
                            break 'outer;
                        }
                        u.push(c);
                    }
                }
                String::from_utf16_lossy(&u)
            } else {
                let mut base: String = short[0..8].iter().map(|&b| if b == 0x05 { 0xE5 as char } else { b as char }).collect();
                base = base.trim_end().into();
                let mut ext: String = short[8..11].iter().map(|&b| b as char).collect();
                ext = ext.trim_end().into();
                if e[12] & 0x08 != 0 {
                    base = base.to_lowercase();
                }
                if e[12] & 0x10 != 0 {
                    ext = ext.to_lowercase();
                }
                if ext.is_empty() { base } else { alloc::format!("{}.{}", base, ext) }
            };
            let start = if lfn.is_empty() { off } else { lfn_start };
            lfn.clear();
            out.push(Ent {
                name,
                short,
                attr: e[11],
                cluster: le16(e, 26) | (le16(e, 20) << 16),
                size: le32(e, 28),
                off,
                lfn_off: start,
            });
        }
        out
    }

    fn read_dir(&mut self, first: u32) -> R<Vec<Ent>> {
        let data = self.read_chain(first, usize::MAX)?;
        let v = self.parse_dir(&data);
        Ok(v.into_iter().filter(|e| e.name != "." && e.name != "..").collect())
    }

    fn walk(&mut self, path: &str) -> R<Option<Ent>> {
        let mut cur = Ent { name: String::new(), short: [0; 11], attr: ATTR_DIR, cluster: self.root, size: 0, off: 0, lfn_off: 0 };
        for comp in path.split('/').filter(|c| !c.is_empty()) {
            if !cur.is_dir() {
                return Ok(None);
            }
            let want = fold(comp);
            let cl = if cur.cluster == 0 { self.root } else { cur.cluster };
            let ents = self.read_dir(cl)?;
            match ents.into_iter().find(|e| fold(&e.name) == want) {
                Some(e) => cur = e,
                None => return Ok(None),
            }
        }
        if cur.is_dir() && cur.cluster == 0 {
            cur.cluster = self.root;
        }
        Ok(Some(cur))
    }

    fn split(path: &str) -> (&str, &str) {
        let p = path.trim_end_matches('/');
        match p.rfind('/') {
            Some(i) => (&p[..i], &p[i + 1..]),
            None => ("", p),
        }
    }

    pub fn stat(&mut self, path: &str) -> Option<(bool, usize)> {
        self.walk(path).ok().flatten().map(|e| (e.is_dir(), e.size as usize))
    }

    pub fn list(&mut self, path: &str) -> Option<Vec<(String, bool, usize)>> {
        let d = self.walk(path).ok()??;
        if !d.is_dir() {
            return None;
        }
        let mut v: Vec<(String, bool, usize)> = self.read_dir(d.cluster).ok()?.into_iter().map(|e| (e.name.clone(), e.is_dir(), e.size as usize)).collect();
        v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.to_lowercase().cmp(&b.0.to_lowercase())));
        Some(v)
    }

    pub fn read(&mut self, path: &str) -> Option<Vec<u8>> {
        let e = self.walk(path).ok()??;
        if e.is_dir() || e.size as usize > MAX_READ {
            return None;
        }
        if e.size == 0 {
            return Some(Vec::new());
        }
        self.read_chain(e.cluster, e.size as usize).ok()
    }

