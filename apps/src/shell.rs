use crate::terminal::{Terminal, R_ACC, R_BAD, R_DIM, R_FG, R_GOOD};
use kernel::drivers::{pit, rtc};
use kernel::fs::{self, fs as FS};
use wm::app::{Action, AppKind};
use alloc::string::{String, ToString};
use alloc::vec::Vec;

pub const COMMANDS: &[&str] = &[
    "help", "zhelp", "clear", "echo", "ls", "cd", "pwd", "cat", "mkdir", "touch", "rm", "mv", "cp", "tree", "edit", "open",
    "whoami", "hostname", "uname", "uptime", "date", "free", "df", "cpu", "zfetch", "neofetch", "theme", "sync",
    "reboot", "shutdown", "poweroff", "panic", "crash", "calc", "cowsay", "colors", "history", "wc", "head", "exit",
    "hexdump", "fortune", "files", "ifconfig", "ping", "traceroute", "chat", "nslookup", "curl", "wget", "browse", "view", "lsusb", "lsblk", "mount", "run", "ps", "kill", "beep", "play", "volume", "cpus", "smptest", "pkg", "update", "motd",
];

fn parse(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quote: Option<char> = None;
    let mut has = false;
    for ch in line.chars() {
        match (quote, ch) {
            (Some(q), c) if c == q => quote = None,
            (Some(_), c) => cur.push(c),
            (None, '"') | (None, '\'') => {
                quote = Some(ch);
                has = true;
            }
            (None, ' ') | (None, '\t') => {
                if has || !cur.is_empty() {
                    out.push(core::mem::take(&mut cur));
                    has = false;
                }
            }
            (None, '|') => {
                if has || !cur.is_empty() {
                    out.push(core::mem::take(&mut cur));
                    has = false;
                }
                out.push("|".to_string());
            }
            (None, '>') => {
                if has || !cur.is_empty() {
                    out.push(core::mem::take(&mut cur));
                    has = false;
                }
                if out.last().map(|s| s == ">").unwrap_or(false) {
                    *out.last_mut().unwrap() = ">>".to_string();
                } else {
                    out.push(">".to_string());
                }
            }
            (None, c) => cur.push(c),
        }
    }
    if has || !cur.is_empty() {
        out.push(cur);
    }
    out
}

pub fn exec(t: &mut Terminal, line: &str) {
    let mut args = parse(line);
    if args.is_empty() {
        return;
    }
    if args.iter().any(|a| a == "|") {
        pipeline(t, &args);
        return;
    }
    let mut redirect: Option<(String, bool)> = None;
    if let Some(pos) = args.iter().position(|a| a == ">" || a == ">>") {
        let append = args[pos] == ">>";
        if let Some(target) = args.get(pos + 1) {
            redirect = Some((fs::resolve(&t.cwd, target), append));
        }
        args.truncate(pos);
        if args.is_empty() {
            return;
        }
        t.capture = Some(String::new());
    }
    run(t, &args);
    if let Some((path, append)) = redirect {
        let out = t.capture.take().unwrap_or_default();
        let r = if append { FS().append(&path, out.as_bytes()) } else { FS().write(&path, out.as_bytes()) };
        if let Err(e) = r {
            err(t, &alloc::format!("{}: {}", path, e));
        }
    }
}

fn err(t: &mut Terminal, msg: &str) {
    t.print_c(msg, R_FG);
    t.print("\n");
}

fn row(t: &mut Terminal, cmd: &str, desc: &str) {
    t.print_c(&alloc::format!("  {:<16}", cmd), R_FG);
    t.print_c(desc, R_DIM);
    t.print("\n");
}

const PRIME_LIMIT: usize = 3_000_000;

fn prime_job(core: usize, cores: usize) -> usize {
    let mut count = if core == 0 { 1 } else { 0 };
    let mut n = 3 + 2 * core;
    while n < PRIME_LIMIT {
        let mut p = true;
        let mut d = 3;
        while d * d <= n {
            if n % d == 0 {
                p = false;
                break;
            }
            d += 2;
        }
        if p {
            count += 1;
        }
        n += 2 * cores;
    }
    count
}

fn start(t: &mut Terminal, prog: &str, args: &[String]) {
    let path = if prog.contains('/') || FS().exists(&fs::resolve(&t.cwd, prog)) { prog.to_string() } else { alloc::format!("/bin/{}", prog) };
    let cwd = t.cwd.clone();
    match kernel::proc::spawn(&path, args, &cwd) {
        Ok(pid) => t.proc = Some(pid),
        Err(e) => err(t, &e),
    }
}

fn program_path(t: &Terminal, prog: &str) -> Option<String> {
    if prog.contains('/') {
        return if FS().exists(&fs::resolve(&t.cwd, prog)) { Some(prog.to_string()) } else { None };
    }
    let bin = alloc::format!("/bin/{}", prog);
    if FS().exists(&bin) { Some(bin) } else { None }
}

fn pipeline(t: &mut Terminal, args: &[String]) {
    let stages: Vec<&[String]> = args.split(|a| a == "|").collect();
    if stages.iter().any(|s| s.is_empty()) {
        err(t, "syntax error near |");
        return;
    }
    if args.iter().any(|a| a == ">" || a == ">>") {
        err(t, "redirects inside a pipeline are not supported here (run sh for that)");
        return;
    }
    let mut paths: Vec<String> = Vec::new();
    for s in &stages {
        match program_path(t, &s[0]) {
            Some(p) => paths.push(p),
            None => {
                err(t, &alloc::format!("{}: pipelines only connect programs in /bin (try: run sh)", s[0]));
                return;
            }
        }
    }
    let console = kernel::proc::new_console();
    let mut prev: Option<kernel::proc::Fd> = None;
    let mut last = 0;
    let cwd = t.cwd.clone();
    let n = stages.len();
    for (i, s) in stages.iter().enumerate() {
        let (next_r, stdout) = if i + 1 < n {
            let (r, w) = kernel::proc::pipe();
            (Some(r), Some(w))
        } else {
            (None, None)
        };
        let l = kernel::proc::Launch { console: Some(console.clone()), stdin: prev.take(), stdout, ppid: 0, gui: None };
        match kernel::proc::spawn_with(&paths[i], &s[1..], &cwd, l) {
            Ok(pid) => last = pid,
            Err(e) => {
                err(t, &e);
                if last != 0 {
                    kernel::proc::terminate_group(last);
                }
                return;
            }
        }
        prev = next_r;
    }
    t.proc = Some(last);
}

fn run(t: &mut Terminal, a: &[String]) {
    let cmd = a[0].as_str();
    let rest = &a[1..];
    match cmd {
        "help" | "zhelp" | "?" => {
            t.print_c("zOS shell - built-in commands\n", R_FG);
            row(t, "ls [dir]", "list files          cd / pwd / tree");
            row(t, "cat <file>", "print a file         head / wc / hexdump");
            row(t, "mkdir touch rm", "create and delete   mv / cp");
            row(t, "echo <text> > f", "write text to a file (>> appends)");
            row(t, "edit <file>", "open a file in Notes");
            row(t, "view <file>", "read a file in the Viewer");
            row(t, "open <app>", "terminal files notes monitor snake paint about browser");
            row(t, "sync", "save the filesystem to disk");
            row(t, "zfetch", "system information");
            row(t, "browse [url]", "open the web browser");
            row(t, "curl <url>", "fetch a page (-I headers, -o file, -k skip cert check, --tlsv1.2)");
            row(t, "wget <url> [file]", "download a file (saves it in the current folder)");
            row(t, "pkg <command>", "install programs and files from zosrs.com (pkg help)");
            row(t, "update  motd", "check for a newer zOS    message of the day");
            row(t, "ping nslookup ifconfig", "network tools (IPv4 and IPv6)");
            row(t, "traceroute <host>", "show the routers on the way to a host (IPv4)");
            row(t, "chat listen <port>", "talk over TCP:  chat connect <host> <port>");
            row(t, "hostname [name]", "show or change the computer name");
            row(t, "run <prog> [args]", "start a user program (ring 3), or just type its name from /bin");
            row(t, "a | b", "pipe one program into another (run sh for redirects)");
            row(t, "ps  kill [-SIG] <pid>", "list user processes, send a signal");
            row(t, "beep [hz] [ms]", "play a tone    play <file.wav> | play stop    volume [0-100]");
            row(t, "cpus  smptest", "list CPU cores; run a parallel benchmark on all of them");
            row(t, "lsusb", "list USB devices");
            row(t, "lsblk mount", "disks and volumes (/mnt)");
            row(t, "free df cpu", "memory, disk and CPU info");
            row(t, "uptime date", "time keeping");
            row(t, "theme [mode]", "dark | light | toggle");
            row(t, "calc <expr>", "integer calculator   cowsay / colors");
            row(t, "reboot", "restart               shutdown / exit");
            t.print_c("Tab completes, Up/Down browse history, Ctrl+L clears.\n", R_DIM);
        }
        "clear" => t.clear(),
        "exit" => t.close = true,
        "echo" => {
            let s = rest.join(" ");
            t.println(&s);
        }
        "pwd" => {
            let c = t.cwd.clone();
            t.println(&c);
        }
        "whoami" => t.println("guest"),
        "hostname" => match rest.first() {
            None => {
                let h = fs::hostname();
                t.println(&h)
            }
            Some(n) => match fs::set_hostname(n) {
                Ok(()) => t.print_c(&alloc::format!("hostname is now {}\n", n), R_GOOD),
                Err(e) => err(t, &alloc::format!("hostname: {}", e)),
            },
        },
        "uname" => t.println(&alloc::format!("zOS {} x86_64 zkernel (Rust)", kernel::VERSION)),
        "cd" => {
            let target = rest.first().map(|s| s.as_str()).unwrap_or("/home/guest");
            let p = fs::resolve(&t.cwd, if target == "~" { "/home/guest" } else { target });
            if FS().is_dir(&p) {
                t.cwd = p;
            } else {
                err(t, &alloc::format!("cd: {}: not a directory", target));
            }
        }
        "ls" => {
            let long = rest.iter().any(|s| s == "-l" || s == "-la");
            let target = rest.iter().find(|s| !s.starts_with('-')).map(|s| s.as_str()).unwrap_or(".");
            let p = fs::resolve(&t.cwd, target);
            if !FS().exists(&p) {
                return err(t, &alloc::format!("ls: {}: no such file or directory", target));
            }
            if !FS().is_dir(&p) {
                let n = fs::basename(&p).to_string();
                return t.println(&n);
            }
            for (name, is_dir, size) in FS().list(&p) {
                if long {
                    t.print_c(&alloc::format!("{} {:>7}  ", if is_dir { "d" } else { "-" }, size), R_DIM);
                }
                if is_dir {
                    t.print_c(&alloc::format!("{}/", name), R_FG);
                } else {
                    t.print(&name);
                }
                t.print(if long { "\n" } else { "   " });
            }
            if !long {
                t.print("\n");
            }
        }
        "tree" => {
            let p = fs::resolve(&t.cwd, rest.first().map(|s| s.as_str()).unwrap_or("."));
            t.print_c(&alloc::format!("{}\n", p), R_FG);
            tree(t, &p, 0);
        }
        "cat" => {
            for f in rest {
                let p = fs::resolve(&t.cwd, f);
                match FS().read(&p).cloned() {
                    Some(d) => {
                        let s = String::from_utf8_lossy(&d).to_string();
                        t.print(&s);
                        if !s.ends_with('\n') {
                            t.print("\n");
                        }
                    }
                    None => err(t, &alloc::format!("cat: {}: no such file", f)),
                }
            }
            if rest.is_empty() {
                err(t, "usage: cat <file>");
            }
        }
        "head" => {
            if let Some(f) = rest.first() {
                let p = fs::resolve(&t.cwd, f);
                match FS().read(&p).cloned() {
                    Some(d) => {
                        for l in String::from_utf8_lossy(&d).lines().take(10) {
                            t.println(l);
                        }
                    }
                    None => err(t, "head: no such file"),
                }
            }
        }
        "wc" => {
            if let Some(f) = rest.first() {
                let p = fs::resolve(&t.cwd, f);
                match FS().read(&p).cloned() {
                    Some(d) => {
                        let s = String::from_utf8_lossy(&d).to_string();
                        t.println(&alloc::format!("{} lines  {} words  {} bytes", s.lines().count(), s.split_whitespace().count(), d.len()));
                    }
                    None => err(t, "wc: no such file"),
                }
            }
        }
        "hexdump" => {
            if let Some(f) = rest.first() {
                let p = fs::resolve(&t.cwd, f);
                match FS().read(&p).cloned() {
                    Some(d) => {
                        for (i, chunk) in d.chunks(16).enumerate().take(32) {
                            let mut hex = String::new();
                            let mut asc = String::new();
                            for b in chunk {
                                hex.push_str(&alloc::format!("{:02x} ", b));
                                asc.push(if (32..127).contains(b) { *b as char } else { '.' });
                            }
                            t.print_c(&alloc::format!("{:06x}  ", i * 16), R_DIM);
                            t.print_c(&alloc::format!("{:<48}", hex), R_FG);
                            t.println(&asc);
                        }
                    }
                    None => err(t, "hexdump: no such file"),
                }
            }
        }
        "mkdir" => {
            for d in rest {
                if let Err(e) = FS().mkdir(&fs::resolve(&t.cwd, d)) {
                    err(t, &alloc::format!("mkdir: {}: {}", d, e));
                }
            }
        }
        "touch" => {
            for f in rest {
                let p = fs::resolve(&t.cwd, f);
                if !FS().exists(&p) {
                    if let Err(e) = FS().write(&p, b"") {
                        err(t, &alloc::format!("touch: {}: {}", f, e));
                    }
                }
            }
        }
        "rm" => {
            for f in rest.iter().filter(|s| !s.starts_with('-')) {
                let p = fs::resolve(&t.cwd, f);
                if FS().is_dir(&p) && !rest.iter().any(|s| s.starts_with('-') && s.contains('r')) {
                    err(t, &alloc::format!("rm: {}: is a directory (use -r)", f));
                } else if let Err(e) = FS().remove(&p) {
                    err(t, &alloc::format!("rm: {}: {}", f, e));
                }
            }
        }
        "mv" | "cp" => {
            if rest.len() != 2 {
                return err(t, &alloc::format!("usage: {} <from> <to>", cmd));
            }
            let from = fs::resolve(&t.cwd, &rest[0]);
            let mut to = fs::resolve(&t.cwd, &rest[1]);
            if FS().is_dir(&to) {
                to = fs::resolve(&to, fs::basename(&from));
            }
            let r = if cmd == "mv" {
                FS().rename(&from, &to)
            } else {
                match FS().read(&from).cloned() {
                    Some(d) => FS().write(&to, &d),
                    None => Err("no such file"),
                }
            };
            if let Err(e) = r {
                err(t, &alloc::format!("{}: {}", cmd, e));
            }
        }
        "view" => {
            let arg = rest.first().map(|f| fs::resolve(&t.cwd, f));
            wm::request(Action::Open(AppKind::Viewer, arg));
        }
        "edit" | "files" => {
            let k = if cmd == "edit" { AppKind::Notes } else { AppKind::Files };
            let arg = rest.first().map(|f| fs::resolve(&t.cwd, f)).or_else(|| if k == AppKind::Files { Some(t.cwd.clone()) } else { None });
            wm::request(Action::Open(k, arg));
        }
        "open" => match rest.first().map(|s| s.as_str()) {
            Some("terminal") => wm::request(Action::Open(AppKind::Terminal, None)),
            Some("files") => wm::request(Action::Open(AppKind::Files, Some(t.cwd.clone()))),
            Some("notes") => wm::request(Action::Open(AppKind::Notes, None)),
            Some("monitor") => wm::request(Action::Open(AppKind::Monitor, None)),
            Some("snake") => wm::request(Action::Open(AppKind::Snake, None)),
            Some("paint") => wm::request(Action::Open(AppKind::Paint, None)),
            Some("about") => wm::request(Action::Open(AppKind::About, None)),
            Some("calculator") => wm::request(Action::Open(AppKind::Calculator, None)),
            Some("settings") => wm::request(Action::Open(AppKind::Settings, None)),
            Some("clock") => wm::request(Action::Open(AppKind::Clock, None)),
            Some("viewer") => wm::request(Action::Open(AppKind::Viewer, None)),
            Some("player") | Some("music") => wm::request(Action::Open(AppKind::Player, None)),
            Some("browser") => wm::request(Action::Open(AppKind::Browser, if rest.len() > 1 { Some(rest[1..].join(" ")) } else { None })),
            _ => err(t, "usage: open <terminal|files|notes|monitor|snake|paint|about|browser|calculator|settings|clock|viewer|player>"),
        },
        "uptime" => {
            let s = pit::ms() / 1000;
            t.println(&alloc::format!("up {}h {}m {}s", s / 3600, (s / 60) % 60, s % 60));
        }
        "date" => {
            let d = rtc::now();
            t.println(&alloc::format!(
                "{} {} {} {:02}:{:02}:{:02} {}",
                rtc::DAYS[rtc::weekday(d.year, d.month, d.day)],
                d.day,
                rtc::MONTHS[(d.month as usize).clamp(1, 12) - 1],
                d.hour,
                d.min,
                d.sec,
                d.year
            ));
        }
        "free" => {
            let used = kernel::mem::heap::ALLOCATOR.used();
            let total = kernel::mem::heap::HEAP_SIZE;
            t.println(&alloc::format!("kernel heap: {} KiB used / {} KiB total", used / 1024, total / 1024));
            t.println(&alloc::format!("physical RAM: {} MiB", kernel::mem::ram_bytes() / (1024 * 1024)));
            bar(t, used * 100 / total);
        }
        "df" => {
            let f = FS();
            t.println(&alloc::format!("{} entries, {} bytes in files", f.count(), f.total_bytes()));
            let sectors = kernel::drivers::ata::sectors();
            if sectors > 0 {
                t.println(&alloc::format!("disk: {} MiB ATA, {}", sectors / 2048, if f.dirty { "unsaved changes (run sync)" } else { "in sync" }));
            } else {
                t.println("disk: none (RAM only - changes are lost on reboot)");
            }
            for m in kernel::fs::mount::mounts().iter_mut() {
                let free = m.vol.free_clusters() as u64;
                let total = m.vol.clusters() as u64;
                let cb = m.vol.total_bytes() / total.max(1);
                t.println(&alloc::format!("/mnt/{}  {}  {} MiB, {} MiB free  {}", m.name, m.vol.kind(), total * cb / 1048576, free * cb / 1048576, m.vol.label()));
            }
        }
        "sync" => match FS().sync() {
            Ok(n) => t.println(&alloc::format!("saved {} bytes to disk", n)),
            Err(e) => err(t, &alloc::format!("sync: {}", e)),
        },
        "cpu" => {
            let c = kernel::arch::cpu_info();
            t.println(&alloc::format!("{}\nvendor: {}\ncores online: {} (of {} reported by ACPI)", c.brand_str(), c.vendor_str(), kernel::arch::smp::cores(), kernel::arch::smp::detected()));
        }
        "cpus" => {
            let c = kernel::arch::cpu_info();
            t.println(c.brand_str());
            let n = kernel::arch::smp::cores();
            for i in 0..n {
                t.println(&alloc::format!("cpu{}  apic id {}  {}", i, kernel::arch::smp::apic_id(i), if i == 0 { "boot processor" } else { "application processor, online" }));
            }
            if kernel::arch::smp::detected() > n {
                t.println(&alloc::format!("{} more reported by ACPI did not start", kernel::arch::smp::detected() - n));
            }
        }
        "smptest" => {
            let n = kernel::arch::smp::cores();
            let t0 = pit::ms();
            let one = kernel::arch::smp::run(prime_job, 1);
            let t1 = pit::ms();
            let all = kernel::arch::smp::run(prime_job, n);
            let t2 = pit::ms();
            let total: usize = all.iter().sum();
            t.println(&alloc::format!("primes below {}: {} (single core) / {} (summed over {} cores)", PRIME_LIMIT, one[0], total, all.len()));
            let (a, b) = ((t1 - t0).max(1), (t2 - t1).max(1));
            t.println(&alloc::format!("1 core: {} ms   {} cores: {} ms   speedup x{}.{:02}", a, all.len(), b, a / b, a * 100 / b % 100));
            if total != one[0] {
                err(t, "results differ between runs");
            }
        }
        "zfetch" | "neofetch" => zfetch(t),
        "ifconfig" | "ip" | "net" => crate::netcmds::ifconfig(t),
        "lsblk" => {
            let disks = kernel::drivers::block::disks();
            if disks.is_empty() {
                t.println("no SATA or NVMe disks found");
            }
            for (i, d) in disks.iter().enumerate() {
                t.println(&alloc::format!("{:<10} {:>8} MiB  {}", d.name, d.sectors / 2048, d.model));
                for p in kernel::fs::mount::parts().iter().filter(|p| p.disk == i && p.name != d.name) {
                    t.println(&alloc::format!("  {:<8} {:>8} MiB  {}{}", p.name, p.sectors / 2048, p.kind, if p.mounted { alloc::format!("  mounted at /mnt/{}", p.name) } else { String::new() }));
                }
                if let Some(p) = kernel::fs::mount::parts().iter().find(|p| p.disk == i && p.name == d.name) {
                    t.println(&alloc::format!("  (whole disk)       {}{}", p.kind, if p.mounted { alloc::format!("  mounted at /mnt/{}", p.name) } else { String::new() }));
                }
            }
        }
        "mount" => {
            let n = if kernel::drivers::block::disks().is_empty() { 0 } else { kernel::fs::mount::scan() };
            t.println(&alloc::format!("{} volume(s) mounted under /mnt", n));
            for m in kernel::fs::mount::mounts().iter() {
                t.println(&alloc::format!("  /mnt/{}", m.name));
            }
        }
        "lsusb" => {
            if !kernel::drivers::usb::present() {
                t.println("no USB controller found");
            } else {
                let list = kernel::drivers::usb::list();
                if list.is_empty() {
                    t.println("USB controller found, no devices attached");
                }
                for l in list {
                    t.println(&l);
                }
            }
        }
        "browse" | "browser" | "www" => wm::request(Action::Open(AppKind::Browser, if rest.is_empty() { None } else { Some(rest.join(" ")) })),
        "ping" => crate::netcmds::ping(t, &rest),
        "traceroute" | "tracert" => crate::netcmds::traceroute(t, &rest),
        "chat" => crate::netcmds::chat(t, &rest),
        "nslookup" | "dig" | "host" => crate::netcmds::nslookup(t, &rest),
        "curl" => crate::netcmds::curl(t, &rest),
        "wget" => crate::netcmds::wget(t, &rest),
        "pkg" => crate::pkg::pkg(t, &rest),
        "update" => crate::netcmds::update(t, &rest),
        "motd" => crate::netcmds::motd(t, &rest),
        "theme" => match rest.first().map(|s| s.as_str()) {
            None => t.println(&alloc::format!("current: {}   usage: theme dark|light|toggle", wm::mode_name())),
            Some("dark") => wm::request(Action::SetDark(true)),
            Some("light") => wm::request(Action::SetDark(false)),
            Some("toggle") => wm::request(Action::SetDark(!wm::dark())),
            _ => err(t, "usage: theme dark|light|toggle"),
        },
        "reboot" => wm::request(Action::Reboot),
        "shutdown" | "poweroff" => wm::request(Action::Shutdown),
        "panic" => panic!("user requested panic from the terminal"),
        "crash" => unsafe {
            core::ptr::write_volatile(0xdead_0000_0000u64 as *mut u8, 1);
        },
        "calc" => {
            let expr = rest.join(" ");
            match calc(&expr) {
                Some(v) => t.println(&alloc::format!("= {}", v)),
                None => err(t, "calc: syntax error (try: calc (2+3)*7)"),
            }
        }
        "history" => {}
        "fortune" => {
            let quotes = [
                "There is no place like 127.0.0.1.",
                "It works on my machine.",
                "Unsafe is just Rust with commitment issues.",
                "A kernel panic a day keeps the boredom away.",
                "Real programmers read the datasheet.",
            ];
            t.println(quotes[(pit::ms() as usize / 7) % quotes.len()]);
        }
        "cowsay" => {
            let msg = if rest.is_empty() { "moo".to_string() } else { rest.join(" ") };
            let bar = "-".repeat(msg.len() + 2);
            t.println(&alloc::format!(" {}\n< {} >\n {}", bar.replace('-', "_"), msg, bar));
            t.println("        \\   ^__^\n         \\  (oo)\\_______\n            (__)\\       )\\/\\\n                ||----w |\n                ||     ||");
        }
        "colors" => {
            for r in [R_FG, R_DIM, crate::terminal::R_FAINT] {
                t.print_c("########  ", r);
            }
            t.print("\n");
        }
        "beep" => {
            let hz = rest.first().and_then(|s| s.parse().ok()).unwrap_or(880);
            let ms = rest.get(1).and_then(|s| s.parse().ok()).unwrap_or(300);
            if !kernel::drivers::audio::beep(hz, ms) {
                err(t, "no sound card (try QEMU with -device AC97)");
            }
        }
        "play" => match rest.first().map(|s| s.as_str()) {
            None => err(t, "usage: play <file.wav> | play stop"),
            Some("stop") => kernel::drivers::audio::stop(),
            Some(f) => {
                let p = fs::resolve(&t.cwd, f);
                match FS().read(&p) {
                    None => err(t, &alloc::format!("play: {}: no such file", f)),
                    Some(d) => match kernel::drivers::audio::play_wav(&d.clone()) {
                        Ok(ms) => t.println(&alloc::format!("playing {} ({}.{:02} s)", f, ms / 1000, ms % 1000 / 10)),
                        Err(e) => err(t, &alloc::format!("play: {}", e)),
                    },
                }
            }
        },
        "volume" => {
            if !kernel::drivers::audio::present() {
                err(t, "no sound card");
            } else if let Some(v) = rest.first().and_then(|s| s.parse::<u8>().ok()) {
                kernel::drivers::audio::set_volume(v);
                t.println(&alloc::format!("volume {}%", kernel::drivers::audio::volume()));
            } else {
                t.println(&alloc::format!("volume {}%", kernel::drivers::audio::volume()));
            }
        }
        "run" => {
            if rest.is_empty() {
                err(t, "usage: run <program> [args]");
            } else {
                start(t, &rest[0], &rest[1..]);
            }
        }
        "ps" => {
            let list = kernel::proc::list();
            if list.is_empty() {
                t.println("no user processes");
            } else {
                t.print_c("  PID  PPID  STATE     PAGES  SLICES  AGE      NAME\n", R_DIM);
                for p in list {
                    t.println(&alloc::format!("{:>5}  {:>4}  {:<8}  {:>5}  {:>6}  {:>5} ms  {}", p.pid, p.ppid, p.state, p.pages, p.slices, p.age_ms, p.name));
                }
            }
        }
        "kill" => {
            let mut sig = kernel::proc::SIGTERM;
            let mut pid_arg: Option<&String> = None;
            for r in rest {
                if let Some(f) = r.strip_prefix('-') {
                    let name = f.trim_start_matches("SIG").to_ascii_uppercase();
                    sig = match name.as_str() {
                        "INT" | "2" => 2,
                        "KILL" | "9" => 9,
                        "USR1" | "10" => 10,
                        "USR2" | "12" => 12,
                        "PIPE" | "13" => 13,
                        "TERM" | "15" => 15,
                        n => match n.parse::<u8>() {
                            Ok(v) if v < 32 => v,
                            _ => {
                                err(t, "usage: kill [-INT|-TERM|-KILL|-USR1|-USR2|-<n>] <pid>");
                                return;
                            }
                        },
                    };
                } else {
                    pid_arg = Some(r);
                }
            }
            match pid_arg.and_then(|s| s.parse::<u32>().ok()) {
                Some(pid) => {
                    if kernel::proc::signal(pid, sig) {
                        t.println(&alloc::format!("sent signal {} to {}", sig, pid));
                    } else {
                        err(t, "kill: no such running process");
                    }
                }
                None => err(t, "usage: kill [-INT|-TERM|-KILL|-USR1|-USR2|-<n>] <pid>"),
            }
        }
        other => {
            let bin = alloc::format!("/bin/{}", other);
            if other.contains('/') && FS().exists(&fs::resolve(&t.cwd, other)) {
                start(t, other, rest);
            } else if FS().exists(&bin) {
                start(t, &bin, rest);
            } else {
                err(t, &alloc::format!("zsh: command not found: {}", other));
            }
        }
    }
}

fn bar(t: &mut Terminal, pct: usize) {
    let filled = (pct.min(100) * 30 / 100).max(if pct > 0 { 1 } else { 0 });
    t.print_c("[", R_DIM);
    t.print_c(&"#".repeat(filled), R_FG);
    t.print_c(&"-".repeat(30 - filled), crate::terminal::R_FAINT);
    t.print_c(&alloc::format!("] {}%\n", pct), R_DIM);
}

fn tree(t: &mut Terminal, dir: &str, depth: usize) {
    let items = FS().list(dir);
    let n = items.len();
    for (i, (name, is_dir, _)) in items.into_iter().enumerate() {
        let prefix: String = "|   ".repeat(depth);
        let branch = if i + 1 == n { "`-- " } else { "|-- " };
        t.print_c(&alloc::format!("{}{}", prefix, branch), R_DIM);
        if is_dir {
            t.print_c(&alloc::format!("{}/\n", name), R_FG);
            let child = if dir == "/" { alloc::format!("/{}", name) } else { alloc::format!("{}/{}", dir, name) };
            tree(t, &child, depth + 1);
        } else {
            t.println(&name);
        }
    }
}

fn zfetch(t: &mut Terminal) {
    let art = [
        "  _____  ____  _____ ",
        " |__  / / __ \\/ ___/ ",
        "   / / / / / /\\__ \\  ",
        "  / /_/ /_/ /___/ /  ",
        " /____/\\____//____/  ",
    ];
    let cpu = kernel::arch::cpu_info();
    let (w, h) = gfx::size();
    let (pw, ph) = (gfx::screen().fb.width, gfx::screen().fb.height);
    let _ = (w, h);
    let (w, h) = (pw, ph);
    let s = pit::ms() / 1000;
    let used = kernel::mem::heap::ALLOCATOR.used() / 1024;
    let info: [(&str, String); 8] = [
        ("OS", alloc::format!("zOS {}", kernel::VERSION)),
        ("Kernel", "zkernel x86_64 (Rust, no_std)".to_string()),
        ("Uptime", alloc::format!("{}m {}s", s / 60, s % 60)),
        ("Display", alloc::format!("{}x{} framebuffer", w, h)),
        ("CPU", cpu.brand_str().replace("(R)", "").replace("(TM)", "").replace(" CPU", "").replace("11th Gen ", "")),
        ("Memory", alloc::format!("{} KiB heap / {} MiB RAM", used, kernel::mem::ram_bytes() / (1024 * 1024))),
        ("Theme", wm::mode_name().to_string()),
        ("Shell", "zsh (zOS shell)".to_string()),
    ];
    t.print("\n");
    let compact = t.cols < 58;
    for i in 0..info.len() {
        if !compact {
            let a = art.get(i).copied().unwrap_or("");
            t.print_c(&alloc::format!("{:<22}", a), R_ACC);
        }
        t.print_c(&alloc::format!(" {:<8}", info[i].0), R_ACC);
        t.print_c(&info[i].1, R_FG);
        t.print("\n");
    }
    t.print(if compact { " " } else { "                       " });
    for r in [R_ACC, R_GOOD, R_BAD, R_DIM, crate::terminal::R_FAINT] {
        t.print_c("#####", r);
    }
    t.print("\n\n");
}

fn calc(s: &str) -> Option<i64> {
    struct P<'a> {
        b: &'a [u8],
        i: usize,
    }
    impl P<'_> {
        fn ws(&mut self) {
            while self.i < self.b.len() && self.b[self.i] == b' ' {
                self.i += 1;
            }
        }
        fn expr(&mut self) -> Option<i64> {
            let mut v = self.term()?;
            loop {
                self.ws();
                match self.b.get(self.i) {
                    Some(b'+') => { self.i += 1; v = v.checked_add(self.term()?)?; }
                    Some(b'-') => { self.i += 1; v = v.checked_sub(self.term()?)?; }
                    _ => return Some(v),
                }
            }
        }
        fn term(&mut self) -> Option<i64> {
            let mut v = self.atom()?;
            loop {
                self.ws();
                match self.b.get(self.i) {
                    Some(b'*') => { self.i += 1; v = v.checked_mul(self.atom()?)?; }
                    Some(b'/') => { self.i += 1; v = v.checked_div(self.atom()?)?; }
                    Some(b'%') => { self.i += 1; v = v.checked_rem(self.atom()?)?; }
                    _ => return Some(v),
                }
            }
        }
        fn atom(&mut self) -> Option<i64> {
            self.ws();
            match self.b.get(self.i)? {
                b'-' => { self.i += 1; Some(-self.atom()?) }
                b'(' => {
                    self.i += 1;
                    let v = self.expr()?;
                    self.ws();
                    if self.b.get(self.i) != Some(&b')') { return None; }
                    self.i += 1;
                    Some(v)
                }
                b'0'..=b'9' => {
                    let mut v: i64 = 0;
                    while let Some(d @ b'0'..=b'9') = self.b.get(self.i) {
                        v = v.checked_mul(10)?.checked_add((d - b'0') as i64)?;
                        self.i += 1;
                    }
                    Some(v)
                }
                _ => None,
            }
        }
    }
    let mut p = P { b: s.as_bytes(), i: 0 };
    let v = p.expr()?;
    p.ws();
    if p.i == p.b.len() { Some(v) } else { None }
}
