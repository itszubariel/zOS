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

impl Vol {
    pub fn mount(disk: usize, start: u64, sectors: u64) -> R<Vol> {
        let mut b = [0u8; 512];
        if !block::read(disk, start, &mut b) || !is_exfat(&b) {
            return Err("not exFAT");
        }
        let spc_shift = b[109] as u32;
        if spc_shift > 25 {
            return Err("bad geometry");
        }
        let total = le64(&b, 72).min(sectors);
        let clusters = le32(&b, 92);
        let mut v = Vol {
            disk,
            start,
            total_sectors: total,
            spc_shift,
            fat_off: le32(&b, 80) as u64,
            heap_off: le32(&b, 88) as u64,
            clusters,
            root: le32(&b, 96),
            bitmap_first: 0,
            bitmap_len: 0,
            bitmap: Vec::new(),
            dirty: None,
            upcase: Vec::new(),
            label: String::new(),
            hint: 2,
            free_count: None,
        };
        if v.root < 2 || v.root >= clusters + 2 {
            return Err("bad root folder");
        }
        let root = Place { first: v.root, nochain: false, len: u64::MAX };
        let data = v.read_place(root, usize::MAX)?;
        let mut upcase_at = None;
        for e in data.chunks_exact(32) {
            match e[0] {
                0x00 => break,
                0x83 => {
                    let n = (e[1] as usize).min(11);
                    let u: Vec<u16> = (0..n).map(|i| le16(e, 2 + i * 2)).collect();
                    v.label = String::from_utf16_lossy(&u);
                }
                0x81 if e[1] & 1 == 0 => {
                    v.bitmap_first = le32(e, 20);
                    v.bitmap_len = le64(e, 24) as usize;
                }
                0x82 => upcase_at = Some((le32(e, 20), le64(e, 24) as usize)),
                _ => {}
            }
        }
        if v.bitmap_first < 2 || v.bitmap_len == 0 || v.bitmap_len > MAX_BITMAP || v.bitmap_len < (clusters as usize).div_ceil(8) {
            return Err("no allocation bitmap");
        }
        v.bitmap = v.read_place(Place { first: v.bitmap_first, nochain: false, len: v.bitmap_len as u64 }, v.bitmap_len).or_else(|_| v.read_place(Place { first: v.bitmap_first, nochain: true, len: v.bitmap_len as u64 }, v.bitmap_len))?;
        if let Some((c, len)) = upcase_at {
            if len <= 256 * 1024 && c >= 2 {
                let raw = v.read_place(Place { first: c, nochain: false, len: len as u64 }, len).or_else(|_| v.read_place(Place { first: c, nochain: true, len: len as u64 }, len))?;
                let words: Vec<u16> = raw.chunks_exact(2).map(|w| u16::from_le_bytes([w[0], w[1]])).collect();
                let mut table: Vec<u16> = Vec::new();
                let mut i = 0;
                while i < words.len() {
                    if words[i] == 0xFFFF && i + 1 < words.len() {
                        let skip = words[i + 1] as usize;
                        for _ in 0..skip {
                            table.push(table.len() as u16);
                        }
                        i += 2;
                    } else {
                        table.push(words[i]);
                        i += 1;
                    }
                    if table.len() > 65536 {
                        break;
                    }
                }
                v.upcase = table;
            }
        }
        Ok(v)
    }

    fn rd(&self, rel: u64, buf: &mut [u8]) -> R<()> {
        if block::read(self.disk, self.start + rel, buf) { Ok(()) } else { Err("disk read error") }
    }
    fn wr(&self, rel: u64, buf: &[u8]) -> R<()> {
        if block::write(self.disk, self.start + rel, buf) { Ok(()) } else { Err("disk write error") }
    }

    fn cb(&self) -> usize {
        512usize << self.spc_shift
    }
    fn lba(&self, c: u32) -> u64 {
        self.heap_off + ((c as u64 - 2) << self.spc_shift)
    }

    fn fat_get(&self, c: u32) -> R<u32> {
        let mut s = [0u8; 512];
        self.rd(self.fat_off + (c as u64 * 4) / 512, &mut s)?;
        Ok(le32(&s, (c as usize * 4) % 512))
    }

    fn fat_set(&self, c: u32, v: u32) -> R<()> {
        let lba = self.fat_off + (c as u64 * 4) / 512;
        let mut s = [0u8; 512];
        self.rd(lba, &mut s)?;
        let o = (c as usize * 4) % 512;
        s[o..o + 4].copy_from_slice(&v.to_le_bytes());
        self.wr(lba, &s)
    }

    fn clusters_of(&self, p: Place) -> R<Vec<u32>> {
        let cb = self.cb() as u64;
        let mut v = Vec::new();
        if p.first < 2 {
            return Ok(v);
        }
        if p.nochain {
            let n = p.len.div_ceil(cb);
            if n > self.clusters as u64 {
                return Err("corrupt folder");
            }
            for i in 0..n {
                v.push(p.first + i as u32);
            }
            return Ok(v);
        }
        let mut c = p.first;
        while (2..self.clusters + 2).contains(&c) {
            v.push(c);
            if v.len() as u32 > self.clusters {
                return Err("corrupt cluster chain");
            }
            let n = self.fat_get(c)?;
            if n == EOC || n < 2 || n == 0xFFFF_FFF7 {
                break;
            }
            c = n;
        }
        Ok(v)
    }

    fn read_place(&self, p: Place, size: usize) -> R<Vec<u8>> {
        let chain = self.clusters_of(p)?;
        let cb = self.cb();
        let want = if size == usize::MAX { chain.len() * cb } else { size.min(chain.len() * cb) };
        let mut out = alloc::vec![0u8; chain.len() * cb];
        let mut i = 0;
        while i * cb < want {
            let mut run = 1;
            while i + run < chain.len() && chain[i + run] == chain[i] + run as u32 && (run + 1) * cb <= 1024 * 1024 && (i + run) * cb < want {
                run += 1;
            }
            self.rd(self.lba(chain[i]), &mut out[i * cb..(i + run) * cb])?;
            i += run;
        }
        out.truncate(want);
        Ok(out)
    }

    fn patch(&self, chain: &[u32], off: usize, bytes: &[u8]) -> R<()> {
        let cb = self.cb();
        let mut done = 0;
        while done < bytes.len() {
            let pos = off + done;
            let c = *chain.get(pos / cb).ok_or("folder overflow")?;
            let within = pos % cb;
            let n = (cb - within).min(bytes.len() - done);
            let sec_off = within / 512 * 512;
            let last = (within + n).div_ceil(512) * 512;
            let mut buf = alloc::vec![0u8; last - sec_off];
            self.rd(self.lba(c) + (sec_off / 512) as u64, &mut buf)?;
            buf[within - sec_off..within - sec_off + n].copy_from_slice(&bytes[done..done + n]);
            self.wr(self.lba(c) + (sec_off / 512) as u64, &buf)?;
            done += n;
        }
        Ok(())
    }

    fn up(&self, c: u16) -> u16 {
        match self.upcase.get(c as usize) {
            Some(u) => *u,
            None => {
                if self.upcase.is_empty() && (b'a' as u16..=b'z' as u16).contains(&c) { c - 32 } else { c }
            }
        }
    }

    fn fold(&self, s: &str) -> Vec<u16> {
        s.encode_utf16().map(|c| self.up(c)).collect()
    }

    fn name_hash(&self, name: &str) -> u16 {
        let mut h: u16 = 0;
        for c in self.fold(name) {
            for b in c.to_le_bytes() {
                h = rot16(h).wrapping_add(b as u16);
            }
        }
        h
    }

    fn parse_dir(&self, data: &[u8], parent: Place) -> Vec<Ent> {
        let mut out = Vec::new();
        let n = data.len() / 32;
        let mut i = 0;
        while i < n {
            let e = &data[i * 32..i * 32 + 32];
            if e[0] == 0 {
                break;
            }
            if e[0] == 0x85 {
                let sec = e[1] as usize;
                if sec >= 2 && i + sec < n && data[(i + 1) * 32] == 0xC0 {
                    let st = &data[(i + 1) * 32..(i + 2) * 32];
                    let name_len = st[3] as usize;
                    let mut units: Vec<u16> = Vec::new();
                    for k in 2..=sec {
                        let f = &data[(i + k) * 32..(i + k + 1) * 32];
                        if f[0] != 0xC1 {
                            break;
                        }
                        for j in 0..15 {
                            units.push(le16(f, 2 + j * 2));
                        }
                    }
                    units.truncate(name_len);
                    out.push(Ent {
                        name: String::from_utf16_lossy(&units),
                        attr: le16(e, 4),
                        first: le32(st, 20),
                        size: le64(st, 24),
                        nochain: st[1] & 2 != 0,
                        parent,
                        pos: i * 32,
                        count: sec + 1,
                    });
                }
                i += sec + 1;
                continue;
            }
            i += 1;
        }
        out
    }

    fn root_place(&self) -> Place {
        Place { first: self.root, nochain: false, len: u64::MAX }
    }

    fn read_dir(&self, p: Place) -> R<Vec<Ent>> {
        let data = self.read_place(p, usize::MAX)?;
        let data = if p.len != u64::MAX { data[..data.len().min(p.len as usize)].to_vec() } else { data };
        Ok(self.parse_dir(&data, p))
    }

    fn walk(&self, path: &str) -> R<Option<Ent>> {
        let mut cur = Ent { name: String::new(), attr: ATTR_DIR, first: self.root, size: u64::MAX, nochain: false, parent: self.root_place(), pos: 0, count: 0 };
        for comp in path.split('/').filter(|c| !c.is_empty()) {
            if !cur.is_dir() {
                return Ok(None);
            }
            let want = self.fold(comp);
            let ents = self.read_dir(cur.place())?;
            match ents.into_iter().find(|e| self.fold(&e.name) == want) {
                Some(e) => cur = e,
                None => return Ok(None),
            }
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
        self.walk(path).ok().flatten().map(|e| (e.is_dir(), if e.is_dir() { 0 } else { e.size as usize }))
    }

    pub fn list(&mut self, path: &str) -> Option<Vec<(String, bool, usize)>> {
        let d = self.walk(path).ok()??;
        if !d.is_dir() {
            return None;
        }
        let mut v: Vec<(String, bool, usize)> = self.read_dir(d.place()).ok()?.into_iter().map(|e| (e.name.clone(), e.is_dir(), if e.is_dir() { 0 } else { e.size as usize })).collect();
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
        self.read_place(e.place(), e.size as usize).ok()
    }

    fn bit(&self, c: u32) -> bool {
        let i = (c - 2) as usize;
        self.bitmap[i / 8] >> (i % 8) & 1 != 0
    }

    fn set_bit(&mut self, c: u32, on: bool) {
        let i = (c - 2) as usize;
        if on {
            self.bitmap[i / 8] |= 1 << (i % 8);
        } else {
            self.bitmap[i / 8] &= !(1 << (i % 8));
        }
        let b = i / 8;
        self.dirty = Some(match self.dirty {
            Some((lo, hi)) => (lo.min(b), hi.max(b)),
            None => (b, b),
        });
    }

    fn flush_bitmap(&mut self) -> R<()> {
        let Some((lo, hi)) = self.dirty.take() else { return Ok(()) };
        let chain = self.clusters_of(Place { first: self.bitmap_first, nochain: false, len: self.bitmap_len as u64 }).ok().filter(|c| c.len() * self.cb() >= self.bitmap_len).unwrap_or_else(|| (0..self.bitmap_len.div_ceil(self.cb()) as u32).map(|i| self.bitmap_first + i).collect());
        let (lo, hi) = (lo / 512 * 512, ((hi / 512) + 1) * 512);
        let hi = hi.min(self.bitmap.len().div_ceil(512) * 512);
        let mut buf = self.bitmap[lo..hi.min(self.bitmap.len())].to_vec();
        buf.resize(hi - lo, 0);
        self.patch(&chain, lo, &buf)
    }

    fn alloc(&mut self, n: usize) -> R<(u32, bool)> {
        if n == 0 {
            return Ok((0, true));
        }
        let total = self.clusters;
        let mut c = self.hint.max(2);
        let mut run = 0usize;
        let mut run_start = 0u32;
        let mut scanned = 0u32;
        while scanned < total {
            if c >= total + 2 {
                c = 2;
                run = 0;
            }
            if !self.bit(c) {
                if run == 0 {
                    run_start = c;
                }
                run += 1;
                if run == n {
                    for k in 0..n as u32 {
                        self.set_bit(run_start + k, true);
                    }
                    self.hint = run_start + n as u32;
                    if let Some(f) = self.free_count.as_mut() {
                        *f = f.saturating_sub(n as u32);
                    }
                    return Ok((run_start, true));
                }
            } else {
                run = 0;
            }
            c += 1;
            scanned += 1;
        }
        let mut got: Vec<u32> = Vec::with_capacity(n);
        for c in 2..total + 2 {
            if !self.bit(c) {
                got.push(c);
                if got.len() == n {
                    break;
                }
            }
        }
        if got.len() < n {
            return Err("disk full");
        }
        for w in 0..got.len() {
            self.set_bit(got[w], true);
            self.fat_set(got[w], if w + 1 < got.len() { got[w + 1] } else { EOC })?;
        }
        if let Some(f) = self.free_count.as_mut() {
            *f = f.saturating_sub(n as u32);
        }
        Ok((got[0], false))
    }

    fn free_place(&mut self, p: Place) -> R<()> {
        for c in self.clusters_of(p)? {
            if (2..self.clusters + 2).contains(&c) {
                self.set_bit(c, false);
                if !p.nochain {
                    self.fat_set(c, 0)?;
                }
                if c < self.hint {
                    self.hint = c;
                }
                if let Some(f) = self.free_count.as_mut() {
                    *f += 1;
                }
            }
        }
        Ok(())
    }

    fn write_clusters(&self, chain: &[u32], data: &[u8]) -> R<()> {
        let cb = self.cb();
        let mut i = 0;
        while i < chain.len() {
            let mut run = 1;
            while i + run < chain.len() && chain[i + run] == chain[i] + run as u32 && (run + 1) * cb <= 1024 * 1024 {
                run += 1;
            }
            let mut buf = alloc::vec![0u8; run * cb];
            let from = i * cb;
            let to = ((i + run) * cb).min(data.len());
            if from < to {
                buf[..to - from].copy_from_slice(&data[from..to]);
            }
            self.wr(self.lba(chain[i]), &buf)?;
            i += run;
        }
        Ok(())
    }

    fn set_checksum(set: &mut [u8]) {
        let mut sum: u16 = 0;
        for (i, b) in set.iter().enumerate() {
            if i == 2 || i == 3 {
                continue;
            }
            sum = rot16(sum).wrapping_add(*b as u16);
        }
        set[2..4].copy_from_slice(&sum.to_le_bytes());
    }

    fn build_set(&self, name: &str, attr: u16, first: u32, size: u64, nochain: bool) -> Vec<u8> {
        let units: Vec<u16> = name.encode_utf16().collect();
        let names = units.len().div_ceil(15);
        let total = 2 + names;
        let mut set = alloc::vec![0u8; total * 32];
        let t = stamp();
        set[0] = 0x85;
        set[1] = (total - 1) as u8;
        set[4..6].copy_from_slice(&attr.to_le_bytes());
        for off in [8, 12, 16] {
            set[off..off + 4].copy_from_slice(&t.to_le_bytes());
        }
        let s = 32;
        set[s] = 0xC0;
        set[s + 1] = if nochain { 3 } else { 1 };
        set[s + 3] = units.len() as u8;
        set[s + 4..s + 6].copy_from_slice(&self.name_hash(name).to_le_bytes());
        set[s + 8..s + 16].copy_from_slice(&size.to_le_bytes());
        set[s + 20..s + 24].copy_from_slice(&first.to_le_bytes());
        set[s + 24..s + 32].copy_from_slice(&size.to_le_bytes());
        for k in 0..names {
            let o = 64 + k * 32;
            set[o] = 0xC1;
            for j in 0..15 {
                let idx = k * 15 + j;
                let u = if idx < units.len() { units[idx] } else { 0 };
                set[o + 2 + j * 2..o + 4 + j * 2].copy_from_slice(&u.to_le_bytes());
            }
        }
        Self::set_checksum(&mut set);
        set
    }

    fn place_chain(&self, p: Place) -> R<Vec<u32>> {
        self.clusters_of(p)
    }

    fn insert_set(&mut self, dir: &Ent, set: &[u8]) -> R<()> {
        let dplace = if dir.size == u64::MAX { self.root_place() } else { dir.place() };
        let data = self.read_place(dplace, usize::MAX)?;
        let data = if dplace.len != u64::MAX { data[..data.len().min(dplace.len as usize)].to_vec() } else { data };
        let slots = data.len() / 32;
        let need = set.len() / 32;
        let mut end = slots;
        let mut i = 0;
        while i < slots {
            if data[i * 32] == 0 {
                end = i;
                break;
            }
            i += 1;
        }
        let mut start = None;
        let mut run = 0;
        let mut k = 0;
        while k < end {
            if data[k * 32] & 0x80 == 0 {
                if run == 0 {
                    start = Some(k);
                }
                run += 1;
                if run == need {
                    break;
                }
            } else {
                run = 0;
                start = None;
            }
            k += 1;
        }
        let mut chain = self.place_chain(dplace)?;
        let slot = if run == need {
            start.unwrap()
        } else if end + need <= slots {
            end
        } else {
            let place_after = self.extend_dir(dir, &chain)?;
            chain = place_after;
            end
        };
        self.patch(&chain, slot * 32, set)
    }

    fn extend_dir(&mut self, dir: &Ent, chain: &[u32]) -> R<Vec<u32>> {
        let (c, _) = self.alloc(1)?;
        let cb = self.cb();
        self.write_clusters(&[c], &[])?;
        let mut all: Vec<u32> = chain.to_vec();
        all.push(c);
        for w in 0..all.len() {
            self.fat_set(all[w], if w + 1 < all.len() { all[w + 1] } else { EOC })?;
        }
        if dir.size != u64::MAX {
            let new_len = dir.size + cb as u64;
            let pchain = self.clusters_of(dir.parent)?;
            let mut hdr = [0u8; 96];
            let pdata = self.read_place(dir.parent, usize::MAX)?;
            let pdata = if dir.parent.len != u64::MAX { pdata[..pdata.len().min(dir.parent.len as usize)].to_vec() } else { pdata };
            let at = dir.pos;
            let total = dir.count * 32;
            let mut set = pdata[at..at + total].to_vec();
            hdr[..0].copy_from_slice(&[]);
            set[32 + 1] = 1;
            set[32 + 8..32 + 16].copy_from_slice(&new_len.to_le_bytes());
            set[32 + 24..32 + 32].copy_from_slice(&new_len.to_le_bytes());
            Self::set_checksum(&mut set);
            self.patch(&pchain, at, &set)?;
        }
        Ok(all)
    }

    fn find_in(&self, dir: &Ent, name: &str) -> R<Option<Ent>> {
        let want = self.fold(name);
        let p = if dir.size == u64::MAX { self.root_place() } else { dir.place() };
        Ok(self.read_dir(p)?.into_iter().find(|e| self.fold(&e.name) == want))
    }

    fn parent_dir(&self, path: &str) -> R<(Ent, String)> {
        let (dir, name) = Self::split(path);
        if name.is_empty() {
            return Err("invalid path");
        }
        let parent = self.walk(dir)?.ok_or("no such directory")?;
        if !parent.is_dir() {
            return Err("not a directory");
        }
        Ok((parent, name.into()))
    }

    fn mark_deleted(&mut self, e: &Ent) -> R<()> {
        let chain = self.clusters_of(e.parent)?;
        let data = self.read_place(e.parent, usize::MAX)?;
        let set = &data[e.pos..e.pos + e.count * 32];
        let mut bytes = set.to_vec();
        for k in 0..e.count {
            bytes[k * 32] &= 0x7F;
        }
        self.patch(&chain, e.pos, &bytes)
    }

    pub fn write(&mut self, path: &str, data: &[u8]) -> R<()> {
        let r = self.write_inner(path, data);
        let f = self.flush_bitmap();
        r.and(f)
    }

    fn write_inner(&mut self, path: &str, data: &[u8]) -> R<()> {
        let (dir, name) = self.parent_dir(path)?;
        if !valid_name(&name) {
            return Err("invalid file name");
        }
        let existing = self.find_in(&dir, &name)?;
        if let Some(e) = &existing {
            if e.is_dir() {
                return Err("is a directory");
            }
        }
        let cb = self.cb();
        let n = data.len().div_ceil(cb);
        let (first, contiguous) = self.alloc(n)?;
        if n > 0 {
            let chain = if contiguous { (0..n as u32).map(|i| first + i).collect() } else { self.clusters_of(Place { first, nochain: false, len: data.len() as u64 })? };
            if let Err(e) = self.write_clusters(&chain, data) {
                let _ = self.free_place(Place { first, nochain: contiguous, len: data.len() as u64 });
                return Err(e);
            }
        }
        let first_out = if n == 0 { 0 } else { first };
        let nochain = n > 0 && contiguous;
        match existing {
            Some(e) => {
                let chain = self.clusters_of(e.parent)?;
                let pdata = self.read_place(e.parent, usize::MAX)?;
                let mut set = pdata[e.pos..e.pos + e.count * 32].to_vec();
                let t = stamp();
                set[12..16].copy_from_slice(&t.to_le_bytes());
                set[32 + 1] = if first_out == 0 { 1 } else if nochain { 3 } else { 1 };
                set[32 + 8..32 + 16].copy_from_slice(&(data.len() as u64).to_le_bytes());
                set[32 + 20..32 + 24].copy_from_slice(&first_out.to_le_bytes());
                set[32 + 24..32 + 32].copy_from_slice(&(data.len() as u64).to_le_bytes());
                Self::set_checksum(&mut set);
                self.patch(&chain, e.pos, &set)?;
                if e.first >= 2 {
                    self.free_place(e.place())?;
                }
            }
            None => {
                let set = self.build_set(&name, 0x20, first_out, data.len() as u64, nochain);
                if let Err(e) = self.insert_set(&dir, &set) {
                    let _ = self.free_place(Place { first, nochain: contiguous, len: data.len() as u64 });
                    return Err(e);
                }
            }
        }
        Ok(())
    }

    pub fn mkdir(&mut self, path: &str) -> R<()> {
        let r = self.mkdir_inner(path);
        let f = self.flush_bitmap();
        r.and(f)
    }

    fn mkdir_inner(&mut self, path: &str) -> R<()> {
        let (dir, name) = self.parent_dir(path)?;
        if !valid_name(&name) {
            return Err("invalid folder name");
        }
        if self.find_in(&dir, &name)?.is_some() {
            return Err("already exists");
        }
        let (c, _) = self.alloc(1)?;
        let cb = self.cb();
        self.write_clusters(&[c], &[])?;
        self.fat_set(c, EOC)?;
        let set = self.build_set(&name, ATTR_DIR, c, cb as u64, false);
        if let Err(e) = self.insert_set(&dir, &set) {
            self.set_bit(c, false);
            let _ = self.fat_set(c, 0);
            return Err(e);
        }
        Ok(())
    }

    pub fn remove(&mut self, path: &str) -> R<()> {
        let r = self.remove_inner(path);
        let f = self.flush_bitmap();
        r.and(f)
    }

    fn remove_inner(&mut self, path: &str) -> R<()> {
        let e = self.walk(path)?.ok_or("no such file or directory")?;
        if e.size == u64::MAX {
            return Err("cannot remove the root folder");
        }
        self.remove_ent(&e)
    }

    fn remove_ent(&mut self, e: &Ent) -> R<()> {
        if e.is_dir() {
            for c in self.read_dir(e.place())? {
                self.remove_ent(&c)?;
            }
        }
        self.mark_deleted(e)?;
        if e.first >= 2 {
            self.free_place(e.place())?;
        }
        Ok(())
    }

    pub fn rename(&mut self, from: &str, to: &str) -> R<()> {
        let r = self.rename_inner(from, to);
        let f = self.flush_bitmap();
        r.and(f)
    }

    fn rename_inner(&mut self, from: &str, to: &str) -> R<()> {
        let e = self.walk(from)?.ok_or("no such file or directory")?;
        if e.size == u64::MAX {
            return Err("cannot move the root folder");
        }
        let (ddir, name) = self.parent_dir(to)?;
        if !valid_name(&name) {
            return Err("invalid name");
        }
        if let Some(x) = self.find_in(&ddir, &name)? {
            if x.pos != e.pos || x.parent.first != e.parent.first {
                return Err("destination exists");
            }
        }
        if e.is_dir() {
            let dest = to.trim_end_matches('/');
            let src = from.trim_end_matches('/');
            if dest.starts_with(&alloc::format!("{}/", src)) {
                return Err("cannot move a folder into itself");
            }
        }
        let set = self.build_set(&name, e.attr, e.first, e.size, e.nochain);
        self.mark_deleted(&e)?;
        let ddir = self.walk(Self::split(to).0)?.ok_or("no such directory")?;
        self.insert_set(&ddir, &set)
    }

    pub fn free_clusters(&mut self) -> u32 {
        if let Some(f) = self.free_count {
            return f;
        }
        let mut n = 0;
        for c in 2..self.clusters + 2 {
            if !self.bit(c) {
                n += 1;
            }
        }
        self.free_count = Some(n);
        n
    }

    pub fn total_bytes(&self) -> u64 {
        self.clusters as u64 * self.cb() as u64
    }

    pub fn kind(&self) -> &'static str {
        "exFAT"
    }
}
