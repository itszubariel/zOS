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

fn safe_dest(d: &str) -> bool {
    d.starts_with('/') && !d.ends_with('/') && !d.split('/').any(|p| p == ".." || p == ".") && !d.starts_with("/mnt")
}

fn safe_path(p: &str) -> bool {
    !p.is_empty() && !p.starts_with('/') && !p.split('/').any(|s| s == ".." || s == ".")
}

fn text<'a>(j: &'a Json, key: &str) -> Result<&'a str, String> {
    j.get(key).and_then(|v| v.str()).ok_or_else(|| format!("index entry is missing \"{}\"", key))
}

fn parse_index(body: &[u8]) -> Result<Vec<Package>, String> {
    let src = core::str::from_utf8(body).map_err(|_| "the index is not text".to_string())?;
    let root = json::parse(src).map_err(|e| format!("bad index: {}", e))?;
    if root.get("format").and_then(|f| f.num()) != Some(1) {
        return Err("unsupported index format".to_string());
    }
    let mut out = Vec::new();
    for p in root.get("packages").map(|a| a.items()).unwrap_or(&[]) {
        let mut files = Vec::new();
        for f in p.get("files").map(|a| a.items()).unwrap_or(&[]) {
            let path = text(f, "path")?.to_string();
            let dest = text(f, "dest")?.to_string();
            let size = f.get("size").and_then(|v| v.num()).ok_or("index entry is missing \"size\"")?;
            let sha256 = text(f, "sha256")?.to_string();
            if !safe_path(&path) || !safe_dest(&dest) || !(0..=MAX_FILE).contains(&size) || sha256.len() != 64 {
                return Err(format!("refusing a suspicious index entry for {}", dest));
            }
            files.push(File { path, dest, size, sha256 });
        }
        if files.is_empty() {
            continue;
        }
        out.push(Package {
            name: text(p, "name")?.to_string(),
            version: text(p, "version")?.to_string(),
            kind: p.get("kind").and_then(|v| v.str()).unwrap_or("file").to_string(),
            desc: p.get("desc").and_then(|v| v.str()).unwrap_or("").to_string(),
            files,
        });
    }
    Ok(out)
}

async fn index(base: &str) -> Result<Vec<Package>, String> {
    let body = download(&format!("{}/index.json", base)).await?;
    parse_index(&body)
}

fn size_text(n: i64) -> String {
    if n < 1024 {
        format!("{} B", n)
    } else {
        format!("{}.{} KiB", n / 1024, (n % 1024) * 10 / 1024)
    }
}

fn usage(t: &mut Terminal) {
    t.print_c("pkg - install programs and files from the zOS package index\n", R_FG);
    let rows = [
        ("pkg list", "everything in the index"),
        ("pkg search <word>", "find a package by name or description"),
        ("pkg info <name>", "what a package contains"),
        ("pkg install <name>...", "download, verify (SHA-256) and install"),
        ("pkg remove <name>...", "delete what a package installed"),
        ("pkg installed", "what is installed here"),
        ("pkg repo [url|reset]", "show or change the index address"),
    ];
    for (a, b) in rows {
        t.print_c(&format!("  {:<24}", a), R_ACC);
        t.print_c(&format!("{}\n", b), R_DIM);
    }
    t.print_c(&format!("index: {}\n", repo()), R_DIM);
}
