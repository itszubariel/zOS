use crate::terminal::{Terminal, R_ACC, R_BAD, R_DIM, R_FG, R_GOOD};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use kernel::fs::{fs as FS, parent};
use net::json::{self, Json};
use net::{http, new_job, say, spawn};

pub const DEFAULT_REPO: &str = "https://pkg.zosrs.com";
const REPO_FILE: &str = "/etc/pkg/repo";
const DB_FILE: &str = "/etc/pkg/installed";
const MAX_FILE: i64 = 8 * 1024 * 1024;

struct File {
    path: String,
    dest: String,
    size: i64,
    sha256: String,
}

struct Package {
    name: String,
    version: String,
    kind: String,
    desc: String,
    files: Vec<File>,
}

struct Installed {
    name: String,
    version: String,
    dests: Vec<String>,
}

fn start(t: &mut Terminal) -> net::Job {
    let j = new_job();
    t.job = Some(j.clone());
    j
}

fn finish(j: &net::Job) {
    j.borrow_mut().done = true;
}

pub fn repo() -> String {
    match FS().read(REPO_FILE).and_then(|d| core::str::from_utf8(d).ok().map(|s| s.trim().to_string())) {
        Some(s) if !s.is_empty() => s,
        _ => DEFAULT_REPO.to_string(),
    }
}

fn ensure_dir(path: &str) {
    let mut cur = String::new();
    for part in path.split('/').filter(|p| !p.is_empty()) {
        cur.push('/');
        cur.push_str(part);
        if !FS().is_dir(&cur) {
            let _ = FS().mkdir(&cur);
        }
    }
}

fn load_db() -> Vec<Installed> {
    let Some(d) = FS().read(DB_FILE) else { return Vec::new() };
    let text = String::from_utf8_lossy(d).to_string();
    let mut out = Vec::new();
    for line in text.lines() {
        let mut f = line.split('\t');
        let (Some(n), Some(v), Some(ds)) = (f.next(), f.next(), f.next()) else { continue };
        out.push(Installed {
            name: n.to_string(),
            version: v.to_string(),
            dests: ds.split(';').filter(|s| !s.is_empty()).map(|s| s.to_string()).collect(),
        });
    }
    out
}

fn save_db(db: &[Installed]) {
    ensure_dir("/etc/pkg");
    let mut s = String::new();
    for e in db {
        s.push_str(&format!("{}\t{}\t{}\n", e.name, e.version, e.dests.join(";")));
    }
    let _ = FS().write(DB_FILE, s.as_bytes());
}

pub async fn download(url: &str) -> Result<Vec<u8>, String> {
    let prog = http::fetch(url);
    loop {
        if prog.borrow().result.is_some() {
            break;
        }
        net::yield_now().await;
    }
    let res = prog.borrow_mut().result.take().unwrap();
    let r = res?;
    if r.status != 200 {
        return Err(format!("{} answered {} {}", url, r.status, r.reason));
    }
    Ok(r.body)
}
