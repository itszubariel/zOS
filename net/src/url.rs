use alloc::string::{String, ToString};
use smoltcp::wire::Ipv4Address;

#[derive(Clone, Debug)]
pub struct Url {
    pub https: bool,
    pub host: String,
    pub port: u16,
    pub path: String,
}

pub fn parse_ipv4(s: &str) -> Option<Ipv4Address> {
    let mut o = [0u8; 4];
    let mut n = 0;
    for part in s.split('.') {
        if n >= 4 || part.is_empty() || part.len() > 3 {
            return None;
        }
        o[n] = part.parse().ok()?;
        n += 1;
    }
    if n == 4 { Some(Ipv4Address::new(o[0], o[1], o[2], o[3])) } else { None }
}

pub fn parse(u: &str) -> Result<Url, String> {
    let u = u.trim();
    let (https, rest) = if let Some(r) = u.strip_prefix("https://") {
        (true, r)
    } else if let Some(r) = u.strip_prefix("http://") {
        (false, r)
    } else if u.contains("://") {
        return Err("unsupported scheme".to_string());
    } else {
        (false, u)
    };
    let rest = rest.split('#').next().unwrap_or("");
    let (hostport, path) = match rest.find(|c| c == '/' || c == '?') {
        Some(i) if rest.as_bytes()[i] == b'/' => (&rest[..i], rest[i..].to_string()),
        Some(i) => (&rest[..i], alloc::format!("/{}", &rest[i..])),
        None => (rest, "/".to_string()),
    };
    let default_port = if https { 443 } else { 80 };
    let (host, port) = if let Some(r) = hostport.strip_prefix('[') {
        let (h, after) = r.split_once(']').ok_or("bad IPv6 address".to_string())?;
        match after.strip_prefix(':') {
            Some(p) if !p.is_empty() => (h, p.parse().map_err(|_| "bad port".to_string())?),
            Some(_) => return Err("bad port".to_string()),
            None => (h, default_port),
        }
    } else {
        match hostport.rsplit_once(':') {
            Some((h, p)) if p.chars().all(|c| c.is_ascii_digit()) && !p.is_empty() => (h, p.parse().map_err(|_| "bad port".to_string())?),
            _ => (hostport, default_port),
        }
    };
    if host.is_empty() {
        return Err("empty host".to_string());
    }
    Ok(Url { https, host: host.to_lowercase(), port, path })
}

impl Url {
    pub fn host_header(&self) -> String {
        if self.host.contains(':') { alloc::format!("[{}]", self.host) } else { self.host.clone() }
    }

    pub fn to_string(&self) -> String {
        let default = if self.https { 443 } else { 80 };
        let p = if self.port == default { String::new() } else { alloc::format!(":{}", self.port) };
        alloc::format!("{}://{}{}{}", if self.https { "https" } else { "http" }, self.host_header(), p, self.path)
    }
}

pub fn join(base: &str, href: &str) -> String {
    let href = href.trim();
    if href.starts_with("http://") || href.starts_with("https://") {
        return href.to_string();
    }
    let Ok(b) = parse(base) else { return href.to_string() };
    let origin = {
        let mut o = b.clone();
        o.path = "/".to_string();
        let s = o.to_string();
        s.trim_end_matches('/').to_string()
    };
    if let Some(r) = href.strip_prefix("//") {
        return alloc::format!("{}://{}", if b.https { "https" } else { "http" }, r);
    }
    if href.starts_with('/') {
        return alloc::format!("{}{}", origin, href);
    }
    if href.starts_with('#') || href.is_empty() {
        return base.split('#').next().unwrap_or(base).to_string();
    }
    if href.starts_with('?') {
        let p = b.path.split('?').next().unwrap_or("/");
        return alloc::format!("{}{}{}", origin, p, href);
    }
    let dir_end = b.path.split('?').next().unwrap_or("/").rfind('/').unwrap_or(0);
    let mut segs: alloc::vec::Vec<&str> = b.path[..dir_end].split('/').filter(|s| !s.is_empty()).collect();
    let (rel, query) = match href.find('?') {
        Some(i) => (&href[..i], &href[i..]),
        None => (href, ""),
    };
    let trailing = rel.ends_with('/');
    for s in rel.split('/') {
        match s {
            "" | "." => {}
            ".." => {
                segs.pop();
            }
            s => segs.push(s),
        }
    }
    let mut path = alloc::format!("/{}", segs.join("/"));
    if trailing && !path.ends_with('/') {
        path.push('/');
    }
    alloc::format!("{}{}{}", origin, path, query)
}
