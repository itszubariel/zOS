use net::{http, new_job, say, spawn};
use crate::terminal::{Terminal, R_ACC, R_BAD, R_DIM, R_FG, R_GOOD};
use alloc::format;
use alloc::string::{String, ToString};

fn start(t: &mut Terminal) -> net::Job {
    let j = new_job();
    t.job = Some(j.clone());
    j
}
fn finish(j: &net::Job) {
    j.borrow_mut().done = true;
}

pub fn ifconfig(t: &mut Terminal) {
    if !net::present() {
        t.print_c("no network adapter found\n", R_BAD);
        t.print_c("(zOS supports Intel e1000, Realtek RTL8139 and virtio-net cards)\n", R_DIM);
        return;
    }
    let n = net::net();
    let m = n.mac;
    t.print_c("eth0", R_ACC);
    t.print(&format!("   {}\n", n.dev.name()));
    t.print_c("  link    ", R_DIM);
    t.print(&format!("{}\n", if net::link_up() { "up" } else { "down" }));
    t.print_c("  mac     ", R_DIM);
    t.print(&format!("{:02x}:{:02x}:{:02x}:{:02x}:{:02x}:{:02x}\n", m[0], m[1], m[2], m[3], m[4], m[5]));
    match &n.cfg {
        Some(c) => {
            t.print_c("  inet    ", R_DIM);
            t.print(&format!("{}/{}\n", c.ip, c.prefix));
            if let Some(g) = c.gw {
                t.print_c("  gateway ", R_DIM);
                t.print(&format!("{}\n", g));
            }
            for d in &c.dns {
                t.print_c("  dns     ", R_DIM);
                t.print(&format!("{}\n", d));
            }
        }
        None => t.print_c("  waiting for a DHCP lease...\n", R_DIM),
    }
    t.print_c("  inet6   ", R_DIM);
    t.print(&format!("{}/64  (link-local)\n", n.link_local));
    if let Some(a) = n.dhcp6.lease {
        if n.v6.map(|v| v.addr) != Some(a) {
            t.print_c("  inet6   ", R_DIM);
            t.print(&format!("{}  (DHCPv6)\n", a));
        }
    }
    for d in &n.dns6 {
        t.print_c("  dns6    ", R_DIM);
        t.print(&format!("{}\n", d));
    }
    match &n.v6 {
        Some(v) => {
            t.print_c("  inet6   ", R_DIM);
            let tag = if n.dhcp6.lease == Some(v.addr) { "  (DHCPv6)" } else { "" };
            t.print(&format!("{}/{}{}\n", v.addr, v.prefix, tag));
            t.print_c("  router6 ", R_DIM);
            t.print(&format!("{}\n", v.router));
        }
        None => t.print_c("  no IPv6 router advertisement received\n", R_DIM),
    }
}

pub fn nslookup(t: &mut Terminal, args: &[String]) {
    let Some(host) = args.first().cloned() else { return t.print_c("usage: nslookup <host>\n", R_BAD) };
    let j = start(t);
    spawn(async move {
        match net::resolve(&host).await {
            Ok(ip) => say(&j, R_FG, format!("{}  ->  {}", host, ip)),
            Err(e) => say(&j, R_BAD, e),
        }
        finish(&j);
    });
}

pub fn ping(t: &mut Terminal, args: &[String]) {
    let Some(host) = args.iter().find(|a| !a.starts_with('-')).cloned() else {
        return t.print_c("usage: ping <host>\n", R_BAD);
    };
    let j = start(t);
    spawn(async move {
        match net::resolve(&host).await {
            Ok(ip) => {
                say(&j, R_DIM, format!("PING {} ({})", host, ip));
                let r = net::ping(ip, 4, &j).await;
                let ok = r.iter().filter(|x| x.is_some()).count();
                say(&j, if ok > 0 { R_GOOD } else { R_BAD }, format!("{} sent, {} received", r.len(), ok));
            }
            Err(e) => say(&j, R_BAD, e),
        }
        finish(&j);
    });
}

pub fn traceroute(t: &mut Terminal, args: &[String]) {
    let Some(host) = args.iter().find(|a| !a.starts_with('-')).cloned() else {
        return t.print_c("usage: traceroute <host>\n", R_BAD);
    };
    let j = start(t);
    spawn(async move {
        match net::resolve(&host).await {
            Ok(net::IpAddress::Ipv4(ip)) => {
                say(&j, R_DIM, format!("traceroute to {} ({}), 16 hops max", host, ip));
                if net::traceroute(ip, 16, &j).await {
                    say(&j, R_GOOD, "reached the destination");
                } else if !j.borrow().cancelled {
                    say(&j, R_BAD, "did not reach the destination");
                }
            }
            Ok(_) => say(&j, R_BAD, "traceroute: only IPv4 addresses are supported"),
            Err(e) => say(&j, R_BAD, e),
        }
        finish(&j);
    });
}

pub fn chat(t: &mut Terminal, args: &[String]) {
    let usage = "usage: chat listen <port>  |  chat connect <host> <port>\n";
    let mode = args.first().map(|s| s.as_str()).unwrap_or("");
    let port = |s: Option<&String>| s.and_then(|p| p.parse::<u16>().ok()).filter(|p| *p > 0);
    let (host, port) = match (mode, port(args.get(1)), port(args.get(2))) {
        ("listen", Some(p), _) => (None, p),
        ("connect", _, Some(p)) if args.len() == 3 => (Some(args[1].clone()), p),
        _ => return t.print_c(usage, R_BAD),
    };
    if !net::present() {
        return t.print_c("chat: no network adapter found\n", R_BAD);
    }
    let j = start(t);
    spawn(async move {
        let conn = match &host {
            Some(h) => match net::resolve(h).await {
                Ok(ip) => {
                    say(&j, R_DIM, format!("connecting to {} port {}...", ip, port));
                    net::Tcp::connect(ip, port).await
                }
                Err(e) => Err(e),
            },
            None => {
                say(&j, R_DIM, format!("waiting for someone to connect to port {}... (Ctrl+C to stop)", port));
                net::Tcp::listen(port, &j).await
            }
        };
        let mut tcp = match conn {
            Ok(c) => c,
            Err(e) => {
                if !j.borrow().cancelled {
                    say(&j, R_BAD, format!("chat: {}", e));
                }
                return finish(&j);
            }
        };
        match tcp.peer() {
            Some(p) => say(&j, R_GOOD, format!("connected to {}. Type a line and press Enter. Ctrl+C leaves.", p)),
            None => say(&j, R_GOOD, "connected. Type a line and press Enter. Ctrl+C leaves."),
        }
        j.borrow_mut().wants_input = true;
        let mut pending: alloc::vec::Vec<u8> = alloc::vec::Vec::new();
        let mut buf = [0u8; 512];
        'chat: loop {
            if j.borrow().cancelled {
                break;
            }
            loop {
                let line = j.borrow_mut().input.pop_front();
                let Some(line) = line else { break };
                let mut data = line.clone().into_bytes();
                data.push(b'\n');
                if tcp.write_all(&data).await.is_err() {
                    say(&j, R_BAD, "chat: the other side is gone");
                    break 'chat;
                }
                say(&j, R_ACC, format!("you:  {}", line));
            }
            match tcp.try_read(&mut buf) {
                Ok(Some(0)) | Err(_) => {
                    say(&j, R_DIM, "the other side closed the connection");
                    break;
                }
                Ok(Some(n)) => {
                    pending.extend_from_slice(&buf[..n]);
                    while let Some(i) = pending.iter().position(|b| *b == b'\n') {
                        let line: alloc::vec::Vec<u8> = pending.drain(..=i).collect();
                        let text = String::from_utf8_lossy(&line[..line.len() - 1]).replace('\r', "");
                        say(&j, R_FG, format!("them: {}", text));
                    }
                }
                Ok(None) => {}
            }
            net::yield_now().await;
        }
        j.borrow_mut().wants_input = false;
        tcp.close().await;
        finish(&j);
    });
}

pub fn wget(t: &mut Terminal, args: &[String]) {
    let mut insecure = false;
    let mut url: Option<String> = None;
    let mut file: Option<String> = None;
    for a in args {
        match a.as_str() {
            "-k" => insecure = true,
            a if a.starts_with('-') => {}
            a if url.is_none() => url = Some(a.to_string()),
            a => file = Some(a.to_string()),
        }
    }
    let Some(url) = url else { return t.print_c("usage: wget [-k] <url> [file]\n", R_BAD) };
    let name = file.unwrap_or_else(|| {
        let path = url.split(['?', '#']).next().unwrap_or("");
        let after = path.split_once("://").map(|(_, r)| r).unwrap_or(path);
        match after.split_once('/') {
            Some((_, p)) if !p.trim_end_matches('/').is_empty() => p.trim_end_matches('/').rsplit('/').next().unwrap_or("index.html").to_string(),
            _ => "index.html".to_string(),
        }
    });
    let mut a = alloc::vec![String::from("-o"), name];
    if insecure {
        a.push(String::from("-k"));
    }
    a.push(url);
    curl(t, &a);
}

pub fn curl(t: &mut Terminal, args: &[String]) {
    let mut headers_only = false;
    let mut insecure = false;
    let mut force12 = false;
    let mut out_file: Option<String> = None;
    let mut url: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-I" | "-i" => headers_only = true,
            "-k" => insecure = true,
            "--tlsv1.2" => force12 = true,
            "-o" => {
                i += 1;
                out_file = args.get(i).cloned();
            }
            a if !a.starts_with('-') => url = Some(a.to_string()),
            _ => {}
        }
        i += 1;
    }
    let Some(url) = url else { return t.print_c("usage: curl [-I] [-k] [--tlsv1.2] [-o file] <url>\n", R_BAD) };
    let j = start(t);
    let cwd = t.cwd.clone();
    spawn(async move {
        let prog = http::fetch_opts(&url, insecure, force12);
        let mut last = String::new();
        loop {
            {
                let p = prog.borrow();
                if p.msg != last && p.result.is_none() {
                    last = p.msg.clone();
                    say(&j, R_DIM, format!("... {}", last));
                }
                if p.result.is_some() {
                    break;
                }
            }
            net::yield_now().await;
        }
        let res = prog.borrow_mut().result.take().unwrap();
        match res {
            Err(e) => say(&j, R_BAD, format!("curl: {}", e)),
            Ok(r) => {
                let ct = r.header("content-type").unwrap_or("?").to_string();
                let color = if r.status < 400 { R_GOOD } else { R_BAD };
                let tls = if r.tls.is_empty() { String::new() } else { format!("   {}", r.tls) };
                say(&j, color, format!("HTTP {} {}   {} bytes   {}{}", r.status, r.reason, r.body.len(), ct, tls));
                if insecure && r.url.starts_with("https://") {
                    say(&j, R_BAD, "certificate was NOT verified (-k)");
                }
                if headers_only {
                    for (k, v) in &r.headers {
                        say(&j, R_DIM, format!("{}: {}", k, v));
                    }
                } else if let Some(name) = out_file {
                    let path = kernel::fs::resolve(&cwd, &name);
                    match kernel::fs::fs().write(&path, &r.body) {
                        Ok(()) => say(&j, R_GOOD, format!("saved {} bytes to {}", r.body.len(), path)),
                        Err(e) => say(&j, R_BAD, format!("could not save: {}", e)),
                    }
                } else {
                    let text = String::from_utf8_lossy(&r.body);
                    let mut shown = 0;
                    for line in text.lines() {
                        if shown > 400 {
                            say(&j, R_DIM, "... (output truncated, use -o file to save everything)");
                            break;
                        }
                        say(&j, R_FG, line.replace('\t', "  "));
                        shown += 1;
                    }
                }
            }
        }
        finish(&j);
    });
}

pub const SITE: &str = "https://zosrs.com";

fn version_key(v: &str) -> (u32, u32, u32) {
    let mut it = v.split(|c: char| !c.is_ascii_digit()).filter(|p| !p.is_empty()).map(|p| p.parse::<u32>().unwrap_or(0));
    (it.next().unwrap_or(0), it.next().unwrap_or(0), it.next().unwrap_or(0))
}

pub fn update(t: &mut Terminal, args: &[String]) {
    if !net::present() {
        return t.print_c("update: no network adapter found\n", R_BAD);
    }
    let url = args.first().cloned().unwrap_or_else(|| format!("{}/api/latest", SITE));
    let j = start(t);
    spawn(async move {
        say(&j, R_DIM, format!("... asking {}", url));
        match crate::pkg::download(&url).await {
            Err(e) => say(&j, R_BAD, format!("update: {}", e)),
            Ok(body) => {
                let parsed = core::str::from_utf8(&body).map_err(|_| String::from("not text")).and_then(net::json::parse);
                match parsed {
                    Err(e) => say(&j, R_BAD, format!("update: unreadable answer ({})", e)),
                    Ok(v) => {
                        let latest = v.get("version").and_then(|x| x.str()).unwrap_or("?").to_string();
                        let date = v.get("released").and_then(|x| x.str()).unwrap_or("?");
                        say(&j, R_FG, format!("this system : zOS {}", kernel::VERSION));
                        say(&j, R_FG, format!("latest      : zOS {}  (released {})", latest, date));
                        let (a, b) = (version_key(kernel::VERSION), version_key(&latest));
                        if b > a {
                            say(&j, R_GOOD, "a newer version is available");
                            if let Some(n) = v.get("notes").and_then(|x| x.str()) {
                                say(&j, R_DIM, format!("what changed: {}", n));
                            }
                            match v.get("iso").and_then(|x| x.get("url")).and_then(|x| x.str()) {
                                Some(u) => say(&j, R_DIM, format!("download    : {}", u)),
                                None => say(&j, R_DIM, format!("get it      : {}/download", SITE)),
                            }
                        } else if b == a {
                            say(&j, R_GOOD, "you are up to date");
                        } else {
                            say(&j, R_DIM, "this build is newer than the latest release");
                        }
                    }
                }
            }
        }
        finish(&j);
    });
}

pub fn motd(t: &mut Terminal, args: &[String]) {
    if !net::present() {
        return t.print_c("motd: no network adapter found\n", R_BAD);
    }
    let url = args.first().cloned().unwrap_or_else(|| format!("{}/api/motd", SITE));
    let j = start(t);
    spawn(async move {
        match crate::pkg::download(&url).await {
            Err(e) => say(&j, R_BAD, format!("motd: {}", e)),
            Ok(body) => {
                let line = String::from_utf8_lossy(&body).trim().to_string();
                let line: String = line.chars().filter(|c| c.is_ascii() && !c.is_control()).take(200).collect();
                say(&j, R_GOOD, line);
            }
        }
        finish(&j);
    });
}
