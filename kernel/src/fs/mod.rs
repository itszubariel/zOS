pub mod exfat;
pub mod fat32;
pub mod mount;

use crate::drivers::ata;
use crate::util::Global;
use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

pub struct Entry {
    pub dir: bool,
    pub data: Vec<u8>,
}

pub struct Fs {
    map: BTreeMap<String, Entry>,
    pub dirty: bool,
}

static FS: Global<Fs> = Global::new();
static mut READS: BTreeMap<String, alloc::boxed::Box<Vec<u8>>> = BTreeMap::new();

fn reads() -> &'static mut BTreeMap<String, alloc::boxed::Box<Vec<u8>>> {
    unsafe { &mut *(&raw mut READS) }
}

fn volume(p: &str) -> Option<(&'static mut mount::Volume, String)> {
    let (i, sub) = mount::route(p)?;
    Some((&mut mount::mounts()[i].vol, sub))
}
pub fn fs() -> &'static mut Fs {
    FS.get()
}

const MAGIC: &[u8; 8] = b"ZOSDISK1";

pub fn init() -> &'static str {
    let mut f = Fs { map: BTreeMap::new(), dirty: false };
    f.map.insert("/".to_string(), Entry { dir: true, data: Vec::new() });
    let loaded = if ata::init() { f.load_disk() } else { false };
    let status = if loaded {
        "restored from disk"
    } else {
        f.populate_defaults();
        if ata::sectors() > 0 { "fresh disk" } else { "ram only" }
    };
    f.map.entry("/mnt".to_string()).or_insert(Entry { dir: true, data: Vec::new() });
    f.map.entry("/bin".to_string()).or_insert(Entry { dir: true, data: Vec::new() });
    if !f.map.contains_key("/home/guest/Music") && f.map.contains_key("/home/guest") {
        let _ = f.mkdir("/home/guest/Music");
        for (name, data) in crate::drivers::audio::demo_files() {
            let _ = f.write(&alloc::format!("/home/guest/Music/{}", name), &data);
        }
    }
    for (name, data) in crate::proc::builtin::BINS {
        f.map.insert(alloc::format!("/bin/{}", name), Entry { dir: false, data: data.to_vec() });
    }
    FS.set(f);
    status
}

pub const HOSTNAME_FILE: &str = "/etc/hostname";
pub const DEFAULT_HOSTNAME: &str = "zos";

pub fn valid_hostname(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 32
        && !name.starts_with('-')
        && !name.ends_with('-')
        && name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

pub fn hostname() -> String {
    match fs().read(HOSTNAME_FILE).and_then(|d| core::str::from_utf8(d).ok().map(|s| s.trim().to_string())) {
        Some(s) if valid_hostname(&s) => s,
        _ => DEFAULT_HOSTNAME.to_string(),
    }
}

pub fn set_hostname(name: &str) -> Result<(), &'static str> {
    if !valid_hostname(name) {
        return Err("a hostname is 1-32 letters (a-z), digits or dashes");
    }
    let mut line = name.to_string();
    line.push('\n');
    fs().write(HOSTNAME_FILE, line.as_bytes())
}

pub fn resolve(cwd: &str, path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    let full = if path.starts_with('/') { path.to_string() } else { alloc::format!("{}/{}", cwd, path) };
    for p in full.split('/') {
        match p {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            p => parts.push(p),
        }
    }
    let mut s = String::from("/");
    s.push_str(&parts.join("/"));
    s
}

pub fn parent(path: &str) -> String {
    match path.rfind('/') {
        Some(0) | None => "/".to_string(),
        Some(i) => path[..i].to_string(),
    }
}
pub fn basename(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

impl Fs {
    pub fn exists(&self, p: &str) -> bool {
        if let Some((v, sub)) = volume(p) {
            return v.stat(&sub).is_some();
        }
        self.map.contains_key(p)
    }
    pub fn is_dir(&self, p: &str) -> bool {
        if let Some((v, sub)) = volume(p) {
            return v.stat(&sub).map(|s| s.0).unwrap_or(false);
        }
        self.map.get(p).map(|e| e.dir).unwrap_or(false)
    }
    pub fn read(&self, p: &str) -> Option<&Vec<u8>> {
        if let Some((v, sub)) = volume(p) {
            if !reads().contains_key(p) {
                let data = v.read(&sub)?;
                reads().insert(p.to_string(), alloc::boxed::Box::new(data));
            }
            let b: &Vec<u8> = reads().get(p)?;
            return Some(unsafe { &*(b as *const Vec<u8>) });
        }
        self.map.get(p).filter(|e| !e.dir).map(|e| &e.data)
    }
    pub fn size(&self, p: &str) -> usize {
        if let Some((v, sub)) = volume(p) {
            return v.stat(&sub).map(|s| s.1).unwrap_or(0);
        }
        self.map.get(p).map(|e| e.data.len()).unwrap_or(0)
    }
    fn mounted_only(p: &str) -> bool {
        p.starts_with("/mnt/") && mount::route(p).is_none()
    }

    pub fn list(&self, dir: &str) -> Vec<(String, bool, usize)> {
        if let Some((v, sub)) = volume(dir) {
            return v.list(&sub).unwrap_or_default();
        }
        let prefix = if dir == "/" { String::from("/") } else { alloc::format!("{}/", dir) };
        let mut v: Vec<(String, bool, usize)> = self
            .map
            .iter()
            .filter(|(k, _)| k.len() > prefix.len() && k.starts_with(&prefix) && !k[prefix.len()..].contains('/'))
            .map(|(k, e)| (k[prefix.len()..].to_string(), e.dir, e.data.len()))
            .collect();
        if dir == "/mnt" {
            for m in mount::mounts().iter() {
                if !v.iter().any(|e| e.0 == m.name) {
                    v.push((m.name.clone(), true, 0));
                }
            }
        }
        v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.to_lowercase().cmp(&b.0.to_lowercase())));
        v
    }

    pub fn mkdir(&mut self, p: &str) -> Result<(), &'static str> {
        reads().clear();
        if let Some((v, sub)) = volume(p) {
            return v.mkdir(&sub);
        }
        if Self::mounted_only(p) {
            return Err("no such disk");
        }
        if self.exists(p) {
            return Err("already exists");
        }
        if !self.is_dir(&parent(p)) {
            return Err("no such directory");
        }
        self.map.insert(p.to_string(), Entry { dir: true, data: Vec::new() });
        self.dirty = true;
        Ok(())
    }

    pub fn write(&mut self, p: &str, data: &[u8]) -> Result<(), &'static str> {
        reads().clear();
        if let Some((v, sub)) = volume(p) {
            return v.write(&sub, data);
        }
        if Self::mounted_only(p) {
            return Err("no such disk");
        }
        if self.is_dir(p) {
            return Err("is a directory");
        }
        if !self.is_dir(&parent(p)) {
            return Err("no such directory");
        }
        self.map.insert(p.to_string(), Entry { dir: false, data: data.to_vec() });
        self.dirty = true;
        Ok(())
    }

    pub fn append(&mut self, p: &str, data: &[u8]) -> Result<(), &'static str> {
        let mut cur = self.read(p).cloned().unwrap_or_default();
        cur.extend_from_slice(data);
        self.write(p, &cur)
    }

    pub fn remove(&mut self, p: &str) -> Result<(), &'static str> {
        reads().clear();
        if p == "/" || p == "/mnt" {
            return Err("cannot remove this");
        }
        if let Some((v, sub)) = volume(p) {
            if sub == "/" {
                return Err("cannot remove a disk root");
            }
            return v.remove(&sub);
        }
        if Self::mounted_only(p) {
            return Err("no such disk");
        }
        if !self.exists(p) {
            return Err("no such file or directory");
        }
        let prefix = alloc::format!("{}/", p);
        let doomed: Vec<String> = self.map.keys().filter(|k| *k == p || k.starts_with(&prefix)).cloned().collect();
        for k in doomed {
            self.map.remove(&k);
        }
        self.dirty = true;
        Ok(())
    }

    pub fn rename(&mut self, from: &str, to: &str) -> Result<(), &'static str> {
        reads().clear();
        match (mount::route(from), mount::route(to)) {
            (Some((a, sa)), Some((b, sb))) => {
                if a != b {
                    return Err("cannot move between disks");
                }
                if sa == "/" {
                    return Err("cannot rename a disk root");
                }
                return mount::mounts()[a].vol.rename(&sa, &sb);
            }
            (None, None) => {}
            _ => return Err("cannot move between disks"),
        }
        if Self::mounted_only(to) {
            return Err("no such disk");
        }
        if !self.exists(from) {
            return Err("no such file or directory");
        }
        if self.exists(to) || !self.is_dir(&parent(to)) {
            return Err("invalid destination");
        }
        let prefix = alloc::format!("{}/", from);
        let keys: Vec<String> = self.map.keys().filter(|k| *k == from || k.starts_with(&prefix)).cloned().collect();
        for k in keys {
            let e = self.map.remove(&k).unwrap();
            let nk = alloc::format!("{}{}", to, &k[from.len()..]);
            self.map.insert(nk, e);
        }
        self.dirty = true;
        Ok(())
    }

    pub fn total_bytes(&self) -> usize {
        self.map.values().map(|e| e.data.len()).sum()
    }
    pub fn count(&self) -> usize {
        self.map.len()
    }

    pub fn unique_name(&self, dir: &str, base: &str, ext: &str) -> String {
        let join = |n: &str| if dir == "/" { alloc::format!("/{}", n) } else { alloc::format!("{}/{}", dir, n) };
        let first = alloc::format!("{}{}", base, ext);
        if !self.exists(&join(&first)) {
            return first;
        }
        for i in 2.. {
            let n = alloc::format!("{} {}{}", base, i, ext);
            if !self.exists(&join(&n)) {
                return n;
            }
        }
        unreachable!()
    }

    fn serialize(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&(self.map.len() as u32).to_le_bytes());
        for (k, e) in &self.map {
            out.extend_from_slice(&(k.len() as u16).to_le_bytes());
            out.extend_from_slice(k.as_bytes());
            out.push(e.dir as u8);
            out.extend_from_slice(&(e.data.len() as u32).to_le_bytes());
            out.extend_from_slice(&e.data);
        }
        out
    }

    fn deserialize(&mut self, d: &[u8]) -> Option<()> {
        let mut p = 0usize;
        let u32_at = |p: usize| d.get(p..p + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
        let n = u32_at(p)? as usize;
        p += 4;
        let mut map = BTreeMap::new();
        for _ in 0..n {
            let kl = u16::from_le_bytes([*d.get(p)?, *d.get(p + 1)?]) as usize;
            p += 2;
            let k = core::str::from_utf8(d.get(p..p + kl)?).ok()?.to_string();
            p += kl;
            let dir = *d.get(p)? != 0;
            p += 1;
            let dl = u32_at(p)? as usize;
            p += 4;
            let data = d.get(p..p + dl)?.to_vec();
            p += dl;
            map.insert(k, Entry { dir, data });
        }
        if !map.contains_key("/") {
            return None;
        }
        self.map = map;
        Some(())
    }

    fn load_disk(&mut self) -> bool {
        let mut sec = [0u8; 512];
        if !ata::read(0, &mut sec) || &sec[0..8] != MAGIC {
            return false;
        }
        let len = u32::from_le_bytes([sec[8], sec[9], sec[10], sec[11]]) as usize;
        if len == 0 || len > (ata::sectors() as usize - 1) * 512 {
            return false;
        }
        let mut data = Vec::with_capacity(len + 512);
        let mut lba = 1;
        while data.len() < len {
            if !ata::read(lba, &mut sec) {
                return false;
            }
            data.extend_from_slice(&sec);
            lba += 1;
        }
        data.truncate(len);
        self.deserialize(&data).is_some()
    }

    pub fn sync(&mut self) -> Result<usize, &'static str> {
        if ata::sectors() == 0 {
            return Err("no disk attached (running RAM-only)");
        }
        let mut data = self.serialize();
        let len = data.len();
        if len > (ata::sectors() as usize - 1) * 512 {
            return Err("disk full");
        }
        while data.len() % 512 != 0 {
            data.push(0);
        }
        let mut head = [0u8; 512];
        head[0..8].copy_from_slice(MAGIC);
        head[8..12].copy_from_slice(&(len as u32).to_le_bytes());
        for (i, chunk) in data.chunks(512).enumerate() {
            let mut s = [0u8; 512];
            s.copy_from_slice(chunk);
            if !ata::write(1 + i as u32, &s) {
                return Err("disk write error");
            }
        }
        if !ata::write(0, &head) {
            return Err("disk write error");
        }
        self.dirty = false;
        Ok(len)
    }

    fn populate_defaults(&mut self) {
        let dirs = ["/home", "/home/guest", "/docs", "/etc", "/tmp"];
        for d in dirs {
            let _ = self.mkdir(d);
        }
        let files: [(&str, &str); 5] = [
            ("/home/guest/welcome.txt", "Welcome to zOS!\n\nThis is a tiny hobby operating system written in Rust.\nEverything you see - the window manager, the apps, the\nfilesystem - runs in a single freestanding kernel.\n\nTry:\n  * Drag windows by their title bars\n  * Resize from the bottom-right corner\n  * Open Terminal and type 'help'\n  * Alt+Tab switches windows, Ctrl+S saves in Notes\n"),
            ("/docs/about.txt", "zOS - a hobby x86_64 kernel.\nBoot: GRUB (Multiboot2) -> long mode -> Rust.\nGraphics: linear framebuffer, software compositor.\nInput: PS/2 keyboard + mouse (with scroll wheel).\nStorage: ATA PIO, tiny serialized filesystem.\n"),
            ("/docs/shortcuts.txt", "Alt+Tab      cycle windows\nAlt+F4       close window\nCtrl+Alt+T   new terminal\nCtrl+S       save (Notes)\nDouble-click a title bar to maximize.\n"),
            ("/etc/motd", "Have a productive day.\n"),
            ("/home/guest/todo.txt", "[x] boot\n[x] draw pixels\n[x] windows\n[ ] take over the world\n"),
        ];
        for (p, c) in files {
            let _ = self.write(p, c.as_bytes());
        }
        self.dirty = false;
    }
}
