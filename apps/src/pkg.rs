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
const KEY_FILE: &str = "/etc/pkg/key";
const MAX_FILE: i64 = 8 * 1024 * 1024;
const BUILTIN_KEY: [u8; 32] = [
    0x16, 0x7a, 0x0c, 0x0a, 0xcb, 0x29, 0xae, 0x44, 0xf1, 0x89, 0xb6, 0x59, 0x56, 0xc5, 0xa6, 0x1a,
    0x40, 0xf9, 0x0e, 0x28, 0x46, 0x74, 0x6c, 0x8b, 0x7a, 0x1b, 0x74, 0xf2, 0x5f, 0xb7, 0x98, 0xa5,
];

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
    depends: Vec<String>,
}

struct Installed {
    name: String,
    version: String,
    dests: Vec<String>,
    depends: Vec<String>,
}

enum Trust {
    Key([u8; 32]),
    Off,
}

fn hex_bytes(s: &str) -> Option<Vec<u8>> {
    let s = s.trim();
    if s.len() % 2 != 0 || !s.is_ascii() {
        return None;
    }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok()).collect()
}

fn hex_text(b: &[u8]) -> String {
    b.iter().map(|x| format!("{:02x}", x)).collect()
}

fn trust() -> Trust {
    let custom = FS().read(KEY_FILE).and_then(|d| core::str::from_utf8(d).ok().map(|s| s.trim().to_string()));
    match custom.as_deref() {
        Some("off") => Trust::Off,
        Some(h) => match hex_bytes(h) {
            Some(b) if b.len() == 32 => {
                let mut k = [0u8; 32];
                k.copy_from_slice(&b);
                Trust::Key(k)
            }
            _ => Trust::Key(BUILTIN_KEY),
        },
        None => Trust::Key(BUILTIN_KEY),
    }
}

fn verify_signature(key: &[u8; 32], body: &[u8], sig_text: &[u8]) -> Result<(), String> {
    let text = core::str::from_utf8(sig_text).map_err(|_| "the signature file is not text".to_string())?;
    let raw = hex_bytes(text).filter(|b| b.len() == 64).ok_or("the signature file is not a 64-byte hex signature")?;
    let pk = ed25519_compact::PublicKey::from_slice(key).map_err(|_| "the trusted public key is invalid".to_string())?;
    let sig = ed25519_compact::Signature::from_slice(&raw).map_err(|_| "the signature is malformed".to_string())?;
    pk.verify(body, &sig).map_err(|_| "the index signature does not match the trusted key".to_string())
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
            depends: f.next().unwrap_or("").split(';').filter(|s| !s.is_empty()).map(|s| s.to_string()).collect(),
        });
    }
    out
}

fn save_db(db: &[Installed]) {
    ensure_dir("/etc/pkg");
    let mut s = String::new();
    for e in db {
        s.push_str(&format!("{}\t{}\t{}\t{}\n", e.name, e.version, e.dests.join(";"), e.depends.join(";")));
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
            depends: p.get("depends").map(|a| a.items()).unwrap_or(&[]).iter().filter_map(|d| d.str()).map(|d| d.to_string()).collect(),
        });
    }
    Ok(out)
}

async fn index(base: &str) -> Result<(Vec<Package>, bool), String> {
    let body = download(&format!("{}/index.json", base)).await?;
    let signed = match trust() {
        Trust::Off => false,
        Trust::Key(k) => {
            let sig = download(&format!("{}/index.json.sig", base)).await.map_err(|e| format!("the index is not signed ({}); `pkg key off` skips the check", e))?;
            verify_signature(&k, &body, &sig)?;
            true
        }
    };
    Ok((parse_index(&body)?, signed))
}

fn plan(pkgs: &[Package], db: &[Installed], names: &[String]) -> Result<Vec<usize>, String> {
    fn visit(pkgs: &[Package], db: &[Installed], name: &str, want: bool, stack: &mut Vec<String>, order: &mut Vec<usize>) -> Result<(), String> {
        let Some(i) = pkgs.iter().position(|p| p.name == name) else {
            return Err(format!("no package called {}", name));
        };
        if order.contains(&i) {
            return Ok(());
        }
        if !want && db.iter().any(|e| e.name == name) {
            return Ok(());
        }
        if stack.iter().any(|s| s == name) {
            return Err(format!("dependency loop: {} -> {}", stack.join(" -> "), name));
        }
        if stack.len() >= 16 {
            return Err("dependencies are nested too deeply".to_string());
        }
        stack.push(name.to_string());
        for d in &pkgs[i].depends {
            visit(pkgs, db, d, false, stack, order).map_err(|e| if e.starts_with("no package called") { format!("{} needs {}, which is not in the index", name, d) } else { e })?;
        }
        stack.pop();
        order.push(i);
        Ok(())
    }
    let mut order = Vec::new();
    for n in names {
        visit(pkgs, db, n, true, &mut Vec::new(), &mut order)?;
    }
    Ok(order)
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
        ("pkg install <name>...", "download, verify and install, with what it needs"),
        ("pkg upgrade [name]...", "install newer versions of what is installed"),
        ("pkg remove <name>...", "delete what a package installed"),
        ("pkg installed", "what is installed here"),
        ("pkg repo [url|reset]", "show or change the index address"),
        ("pkg key [hex|off|reset]", "show or change the key index signatures are checked with"),
    ];
    for (a, b) in rows {
        t.print_c(&format!("  {:<24}", a), R_ACC);
        t.print_c(&format!("{}\n", b), R_DIM);
    }
    t.print_c(&format!("index: {}\n", repo()), R_DIM);
}

pub fn pkg(t: &mut Terminal, args: &[String]) {
    let sub = args.first().map(|s| s.as_str()).unwrap_or("help");
    let rest: Vec<String> = args.iter().skip(1).cloned().collect();
    match sub {
        "help" | "-h" | "--help" => usage(t),
        "repo" => match rest.first().map(|s| s.as_str()) {
            None => t.print(&format!("{}\n", repo())),
            Some("reset") => {
                let _ = FS().remove(REPO_FILE);
                t.print_c(&format!("index reset to {}\n", DEFAULT_REPO), R_GOOD);
            }
            Some(u) => {
                let u = u.trim_end_matches('/');
                if !(u.starts_with("http://") || u.starts_with("https://")) {
                    return t.print_c("pkg: the address must start with http:// or https://\n", R_BAD);
                }
                ensure_dir("/etc/pkg");
                let _ = FS().write(REPO_FILE, u.as_bytes());
                t.print_c(&format!("index is now {}\n", u), R_GOOD);
            }
        },
        "key" => match rest.first().map(|s| s.as_str()) {
            None => match trust() {
                Trust::Off => t.print_c("signature checking is OFF: only SHA-256 hashes from the index are checked\n", R_BAD),
                Trust::Key(k) => {
                    let custom = FS().read(KEY_FILE).is_some();
                    t.print_c(&format!("index signatures are checked with the {} key\n", if custom { "custom" } else { "built-in" }), R_FG);
                    t.print(&format!("{}\n", hex_text(&k)));
                }
            },
            Some("reset") => {
                let _ = FS().remove(KEY_FILE);
                t.print_c("back to the built-in key\n", R_GOOD);
            }
            Some("off") => {
                ensure_dir("/etc/pkg");
                let _ = FS().write(KEY_FILE, b"off");
                t.print_c("signature checking is off: anything the index says is trusted if the hashes match\n", R_BAD);
            }
            Some(h) => match hex_bytes(h) {
                Some(b) if b.len() == 32 => {
                    ensure_dir("/etc/pkg");
                    let _ = FS().write(KEY_FILE, hex_text(&b).as_bytes());
                    t.print_c("custom key saved\n", R_GOOD);
                }
                _ => t.print_c("pkg: a key is 64 hex digits (an ed25519 public key)\n", R_BAD),
            },
        },
        "installed" => {
            let db = load_db();
            if db.is_empty() {
                t.print_c("nothing installed with pkg\n", R_DIM);
            }
            for e in db {
                t.print_c(&format!("{:<14}", e.name), R_ACC);
                t.print(&format!("{:<8} {}\n", e.version, e.dests.join(" ")));
                if !e.depends.is_empty() {
                    t.print_c(&format!("{:<14}needs {}\n", "", e.depends.join(", ")), R_DIM);
                }
            }
        }
        "remove" | "rm" | "uninstall" => {
            if rest.is_empty() {
                return t.print_c("usage: pkg remove <name>...\n", R_BAD);
            }
            let mut db = load_db();
            let force = rest.iter().any(|a| a == "-f" || a == "--force");
            let rest: Vec<String> = rest.into_iter().filter(|a| a != "-f" && a != "--force").collect();
            for name in &rest {
                match db.iter().position(|e| &e.name == name) {
                    None => t.print_c(&format!("pkg: {} is not installed\n", name), R_BAD),
                    Some(_) if !force && db.iter().any(|o| &o.name != name && o.depends.contains(name) && !rest.contains(&o.name)) => {
                        let users: Vec<String> = db.iter().filter(|o| &o.name != name && o.depends.contains(name)).map(|o| o.name.clone()).collect();
                        t.print_c(&format!("pkg: {} is needed by {}; remove those first or use -f\n", name, users.join(", ")), R_BAD);
                    }
                    Some(i) => {
                        let e = db.remove(i);
                        for d in &e.dests {
                            let _ = FS().remove(d);
                        }
                        t.print_c(&format!("removed {} {} ({} files)\n", e.name, e.version, e.dests.len()), R_GOOD);
                    }
                }
            }
            save_db(&db);
        }
        "list" | "ls" | "search" | "info" | "install" | "add" | "upgrade" => {
            if matches!(sub, "install" | "add" | "info") && rest.is_empty() {
                return t.print_c(&format!("usage: pkg {} <name>...\n", sub), R_BAD);
            }
            if sub == "search" && rest.is_empty() {
                return t.print_c("usage: pkg search <word>\n", R_BAD);
            }
            if !net::present() {
                return t.print_c("pkg: no network adapter found\n", R_BAD);
            }
            let sub = sub.to_string();
            let base = repo();
            let j = start(t);
            spawn(async move {
                run(&j, &sub, &rest, &base).await;
                finish(&j);
            });
        }
        other => {
            t.print_c(&format!("pkg: unknown command \"{}\"\n", other), R_BAD);
            usage(t);
        }
    }
}

async fn run(j: &net::Job, sub: &str, rest: &[String], base: &str) {
    say(j, R_DIM, format!("... reading {}/index.json", base));
    let pkgs = match index(base).await {
        Ok((p, signed)) => {
            if signed {
                say(j, R_GOOD, "index signature ok");
            } else {
                say(j, R_BAD, "warning: signature checking is off, only hashes are checked");
            }
            p
        }
        Err(e) => return say(j, R_BAD, format!("pkg: {}", e)),
    };
    let db = load_db();
    let installed = |n: &str| db.iter().find(|e| e.name == n).map(|e| e.version.clone());
    match sub {
        "list" | "ls" | "search" => {
            let q = rest.first().map(|s| s.to_lowercase());
            let mut shown = 0;
            for p in &pkgs {
                if let Some(q) = &q {
                    if !p.name.to_lowercase().contains(q.as_str()) && !p.desc.to_lowercase().contains(q.as_str()) {
                        continue;
                    }
                }
                shown += 1;
                let total: i64 = p.files.iter().map(|f| f.size).sum();
                let mark = match installed(&p.name) {
                    Some(v) if v == p.version => "  [installed]",
                    Some(_) => "  [other version installed]",
                    None => "",
                };
                say(
                    j,
                    R_FG,
                    format!("{:<12} {:<7} {:>10}  {}{}", p.name, p.version, size_text(total), p.desc, mark),
                );
            }
            if shown == 0 {
                say(j, R_DIM, "no packages match");
            } else {
                say(j, R_DIM, format!("{} package(s). Install one with: pkg install <name>", shown));
            }
        }
        "info" => {
            for name in rest {
                let Some(p) = pkgs.iter().find(|p| &p.name == name) else {
                    say(j, R_BAD, format!("pkg: no package called {}", name));
                    continue;
                };
                say(j, R_ACC, format!("{} {}  ({})", p.name, p.version, p.kind));
                say(j, R_FG, p.desc.clone());
                if !p.depends.is_empty() {
                    say(j, R_DIM, format!("  needs: {}", p.depends.join(", ")));
                }
                for f in &p.files {
                    say(j, R_DIM, format!("  {}  {}  sha256 {}", f.dest, size_text(f.size), f.sha256));
                }
            }
        }
        "upgrade" => {
            let mut db = load_db();
            if db.is_empty() {
                return say(j, R_DIM, "nothing installed with pkg");
            }
            let wanted: Vec<String> = if rest.is_empty() { db.iter().map(|e| e.name.clone()).collect() } else { rest.to_vec() };
            let mut upgraded = 0;
            for name in &wanted {
                let Some(have) = db.iter().find(|e| &e.name == name).map(|e| e.version.clone()) else {
                    say(j, R_BAD, format!("pkg: {} is not installed", name));
                    continue;
                };
                let Some(p) = pkgs.iter().find(|p| &p.name == name) else {
                    say(j, R_DIM, format!("{} is not in the index any more, leaving it", name));
                    continue;
                };
                if !newer(&have, &p.version) {
                    say(j, R_DIM, format!("{} {} is up to date", name, have));
                    continue;
                }
                let missing: Vec<String> = p.depends.iter().filter(|d| !db.iter().any(|e| &e.name == *d)).cloned().collect();
                let order = match plan(&pkgs, &db, &missing) {
                    Ok(o) => o,
                    Err(e) => {
                        say(j, R_BAD, format!("pkg: {}", e));
                        continue;
                    }
                };
                let mut ok = true;
                for i in order {
                    say(j, R_ACC, format!("installing {} {} (needed by {})", pkgs[i].name, pkgs[i].version, name));
                    if !install_one(j, base, &pkgs[i], &mut db).await {
                        ok = false;
                        break;
                    }
                }
                if !ok {
                    continue;
                }
                say(j, R_ACC, format!("upgrading {} {} -> {}", name, have, p.version));
                if install_one(j, base, p, &mut db).await {
                    upgraded += 1;
                }
            }
            say(j, if upgraded > 0 { R_GOOD } else { R_DIM }, format!("{} package(s) upgraded", upgraded));
        }
        _ => {
            let mut db = load_db();
            let known: Vec<String> = rest.iter().filter(|n| {
                let ok = pkgs.iter().any(|p| &p.name == *n);
                if !ok {
                    say(j, R_BAD, format!("pkg: no package called {}", n));
                }
                ok
            }).cloned().collect();
            let order = match plan(&pkgs, &db, &known) {
                Ok(o) => o,
                Err(e) => return say(j, R_BAD, format!("pkg: {}", e)),
            };
            let extra: Vec<&str> = order.iter().map(|&i| pkgs[i].name.as_str()).filter(|n| !known.iter().any(|k| k == n)).collect();
            if !extra.is_empty() {
                say(j, R_DIM, format!("also installing what they need: {}", extra.join(", ")));
            }
            for i in order {
                let p = &pkgs[i];
                say(j, R_ACC, format!("installing {} {} ({} file(s))", p.name, p.version, p.files.len()));
                if !install_one(j, base, p, &mut db).await {
                    break;
                }
            }
        }
    }
}

fn newer(have: &str, index: &str) -> bool {
    let nums = |v: &str| -> Option<Vec<u64>> { v.split('.').map(|p| p.parse::<u64>().ok()).collect() };
    match (nums(have), nums(index)) {
        (Some(a), Some(b)) => b > a,
        _ => have != index,
    }
}

async fn install_one(j: &net::Job, base: &str, p: &Package, db: &mut Vec<Installed>) -> bool {
    let mut staged: Vec<(&File, Vec<u8>)> = Vec::new();
    for f in &p.files {
        let url = format!("{}/{}", base, f.path);
        say(j, R_DIM, format!("... {}", f.path));
        let body = match download(&url).await {
            Ok(b) => b,
            Err(e) => {
                say(j, R_BAD, format!("pkg: {}", e));
                return false;
            }
        };
        if body.len() as i64 != f.size {
            say(j, R_BAD, format!("pkg: {} is {} bytes, the index says {}. Nothing installed.", f.path, body.len(), f.size));
            return false;
        }
        let sum = net::sha256_hex(&body);
        if sum != f.sha256.to_lowercase() {
            say(j, R_BAD, format!("pkg: SHA-256 of {} does not match the index. Nothing installed.", f.path));
            return false;
        }
        say(j, R_GOOD, format!("    sha256 ok  {}", size_text(f.size)));
        staged.push((f, body));
    }
    let mut dests = Vec::new();
    for (f, body) in &staged {
        ensure_dir(&parent(&f.dest));
        match FS().write(&f.dest, body) {
            Ok(()) => dests.push(f.dest.clone()),
            Err(e) => {
                say(j, R_BAD, format!("pkg: could not write {}: {}", f.dest, e));
                return false;
            }
        }
    }
    if let Some(old) = db.iter().find(|e| e.name == p.name) {
        for d in &old.dests {
            if !dests.contains(d) {
                let _ = FS().remove(d);
            }
        }
    }
    db.retain(|e| e.name != p.name);
    db.push(Installed { name: p.name.clone(), version: p.version.clone(), dests: dests.clone(), depends: p.depends.clone() });
    save_db(db);
    say(j, R_GOOD, format!("installed {} {}: {}", p.name, p.version, dests.join(" ")));
    if p.kind == "program" {
        say(j, R_DIM, format!("run it by typing its name: {}", p.name));
    }
    true
}
