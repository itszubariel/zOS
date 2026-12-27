use super::url::{self, Url};
use super::{resolve, Tcp};
use alloc::format;
use alloc::rc::Rc;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::cell::RefCell;

pub struct Response {
    pub status: u16,
    pub reason: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
    pub url: String,
    pub verified: bool,
    pub tls: &'static str,
}

impl Response {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
    }
}

pub struct Prog {
    pub msg: String,
    pub got: usize,
    pub cancelled: bool,
    pub insecure: bool,
    pub force12: bool,
    pub method: &'static str,
    pub body: Vec<u8>,
    pub content_type: String,
    pub result: Option<Result<Response, String>>,
}
pub type Progress = Rc<RefCell<Prog>>;

pub const CANCELLED: &str = "cancelled";

pub fn cancel(p: &Progress) {
    p.borrow_mut().cancelled = true;
}

fn alive(p: &Progress) -> Result<(), String> {
    if p.borrow().cancelled { Err(CANCELLED.to_string()) } else { Ok(()) }
}

const MAX_BODY: usize = 8 * 1024 * 1024;

pub fn fetch(url: &str) -> Progress {
    fetch_with(url, false)
}

pub fn fetch_with(url: &str, insecure: bool) -> Progress {
    fetch_opts(url, insecure, false)
}

pub fn fetch_opts(url: &str, insecure: bool, force12: bool) -> Progress {
    request(url, insecure, force12, "GET", Vec::new(), String::new())
}

pub fn post_form(url: &str, insecure: bool, body: Vec<u8>) -> Progress {
    request(url, insecure, false, "POST", body, "application/x-www-form-urlencoded".to_string())
}

fn request(url: &str, insecure: bool, force12: bool, method: &'static str, body: Vec<u8>, content_type: String) -> Progress {
    let p: Progress = Rc::new(RefCell::new(Prog { msg: "Starting".to_string(), got: 0, cancelled: false, insecure, force12, method, body, content_type, result: None }));
    let (p2, u) = (p.clone(), url.to_string());
    super::spawn(async move {
        let r = get(&u, &p2).await;
        p2.borrow_mut().result = Some(r);
    });
    p
}

fn set(p: &Progress, s: String) {
    p.borrow_mut().msg = s;
}

pub async fn get(start: &str, prog: &Progress) -> Result<Response, String> {
    let mut cur = start.to_string();
    for _ in 0..6 {
        alive(prog)?;
        let u = url::parse(&cur)?;
        let r = once(&u, prog).await?;
        if matches!(r.status, 301 | 302 | 303 | 307 | 308) {
            if let Some(loc) = r.header("location") {
                if r.status != 307 && r.status != 308 {
                    let mut p = prog.borrow_mut();
                    p.method = "GET";
                    p.body = Vec::new();
                    p.content_type = String::new();
                }
                cur = url::join(&cur, loc);
                set(prog, format!("Redirected to {}", cur));
                continue;
            }
        }
        return Ok(Response { url: cur, ..r });
    }
    Err("too many redirects".to_string())
}

trait Io {
    async fn read(&mut self, b: &mut [u8]) -> Result<usize, String>;
    async fn write_all(&mut self, b: &[u8]) -> Result<(), String>;
}
impl Io for Tcp {
    async fn read(&mut self, b: &mut [u8]) -> Result<usize, String> {
        Tcp::read(self, b).await
    }
    async fn write_all(&mut self, b: &[u8]) -> Result<(), String> {
        Tcp::write_all(self, b).await
    }
}

impl Io for super::tls12::Tls12 {
    async fn read(&mut self, b: &mut [u8]) -> Result<usize, String> {
        super::tls12::Tls12::read(self, b).await
    }
    async fn write_all(&mut self, b: &[u8]) -> Result<(), String> {
        super::tls12::Tls12::write_all(self, b).await
    }
}

type TlsConn<'a> = embedded_tls::TlsConnection<'a, super::tls::TcpIo, embedded_tls::Aes128GcmSha256>;
struct TlsIo<'a>(TlsConn<'a>);
impl Io for TlsIo<'_> {
    async fn read(&mut self, b: &mut [u8]) -> Result<usize, String> {
        use embedded_tls::TlsError;
        match self.0.read(b).await {
            Ok(n) => Ok(n),
            Err(TlsError::ConnectionClosed) | Err(TlsError::Io(_)) | Err(TlsError::IoError) => Ok(0),
            Err(e) => Err(format!("tls read: {:?}", e)),
        }
    }
    async fn write_all(&mut self, b: &[u8]) -> Result<(), String> {
        let mut data = b;
        while !data.is_empty() {
            let n = self.0.write(data).await.map_err(|e| format!("tls write: {:?}", e))?;
            data = &data[n..];
        }
        self.0.flush().await.map_err(|e| format!("tls flush: {:?}", e))
    }
}

async fn once(u: &Url, prog: &Progress) -> Result<Response, String> {
    let mut r = once_inner(u, prog).await;
    for _ in 0..4 {
        let Err(e) = &r else { break };
        if !e.starts_with("TLS certificate:") {
            break;
        }
        let Some(url) = super::verify::take_aia() else { break };
        set(prog, format!("Fetching the missing intermediate certificate from {}", url));
        if !fetch_intermediate(&url, prog).await {
            break;
        }
        r = once_inner(u, prog).await;
    }
    r
}

async fn fetch_intermediate(url: &str, prog: &Progress) -> bool {
    let p = fetch_opts(url, false, false);
    loop {
        if alive(prog).is_err() {
            cancel(&p);
            return false;
        }
        if p.borrow().result.is_some() {
            break;
        }
        super::yield_now().await;
    }
    let Some(Ok(r)) = p.borrow_mut().result.take() else { return false };
    r.status == 200 && r.body.len() < 16 * 1024 && super::verify::add_intermediate(&r.body)
}

async fn once_inner(u: &Url, prog: &Progress) -> Result<Response, String> {
    if !super::present() {
        return Err("no network adapter found".into());
    }
    set(prog, format!("Resolving {}", u.host));
    let ip = resolve(&u.host).await?;
    alive(prog)?;
    let insecure = prog.borrow().insecure;
    let mut why13 = None;
    if u.https {
        if !prog.borrow().force12 {
            set(prog, format!("Connecting to {}", ip));
            let tcp = Tcp::connect(ip, u.port).await?;
            alive(prog)?;
            set(prog, "Securing connection (TLS 1.3)".to_string());
            let mut rb = alloc::vec![0u8; 16640];
            let mut wb = alloc::vec![0u8; 16640];
            let mut conn = embedded_tls::TlsConnection::new(super::tls::TcpIo(tcp), &mut rb, &mut wb);
            let cfg = embedded_tls::TlsConfig::new().with_server_name(&u.host);
            let reason: super::verify::Reason = Rc::new(RefCell::new(None));
            let provider = super::tls::Provider::new(!insecure, reason.clone());
            match conn.open(embedded_tls::TlsContext::new(&cfg, provider)).await {
                Ok(()) => {
                    let mut io = TlsIo(conn);
                    let mut r = exchange(&mut io, u, prog).await;
                    if let Ok(r) = r.as_mut() {
                        r.verified = !insecure;
                        r.tls = "TLS 1.3";
                    }
                    return r;
                }
                Err(e) => {
                    if let Some(why) = reason.borrow().as_ref() {
                        return Err(format!("TLS certificate: {}", why));
                    }
                    alive(prog)?;
                    why13 = Some(format!("{:?}", e));
                }
            }
        }
        set(prog, format!("Connecting to {}", ip));
        let tcp = Tcp::connect(ip, u.port).await?;
        alive(prog)?;
        set(prog, "Securing connection (TLS 1.2)".to_string());
        let reason: super::verify::Reason = Rc::new(RefCell::new(None));
        return match super::tls12::connect(tcp, &u.host, !insecure, super::tls::unix_now(), reason.clone()).await {
            Ok(mut io) => {
                let mut r = exchange(&mut io, u, prog).await;
                if let Ok(r) = r.as_mut() {
                    r.verified = !insecure;
                    r.tls = "TLS 1.2";
                }
                r
            }
            Err(e) => Err(match (reason.borrow().as_ref(), why13) {
                (Some(why), _) => format!("TLS certificate: {}", why),
                (None, Some(w13)) => format!("TLS handshake failed: {} (TLS 1.3: {})", e, w13),
                (None, None) => format!("TLS handshake failed: {}", e),
            }),
        };
    }
    set(prog, format!("Connecting to {}", ip));
    let mut tcp = Tcp::connect(ip, u.port).await?;
    alive(prog)?;
    exchange(&mut tcp, u, prog).await
}

async fn exchange<S: Io>(tcp: &mut S, u: &Url, prog: &Progress) -> Result<Response, String> {
    let (method, body, ctype) = {
        let p = prog.borrow();
        (p.method, p.body.clone(), p.content_type.clone())
    };
    let mut req = format!(
        "{} {} HTTP/1.1\r\nHost: {}\r\nUser-Agent: Mozilla/5.0 (compatible; zOS/{}; hobby kernel)\r\nAccept: text/html,text/plain;q=0.9,*/*;q=0.5\r\nAccept-Encoding: identity\r\nConnection: close\r\n",
        method,
        u.path,
        u.host_header(),
        kernel::VERSION
    );
    if method == "POST" {
        req.push_str(&format!("Content-Type: {}\r\nContent-Length: {}\r\n", ctype, body.len()));
    }
    req.push_str("\r\n");
    set(prog, "Sending request".to_string());
    let mut out = req.into_bytes();
    out.extend_from_slice(&body);
    tcp.write_all(&out).await?;
    set(prog, "Waiting for response".to_string());

    let mut raw: Vec<u8> = Vec::new();
    let mut buf = alloc::vec![0u8; 8192];
    let mut head_end = None;
    loop {
        alive(prog)?;
        let n = tcp.read(&mut buf).await?;
        if n == 0 {
            break;
        }
        raw.extend_from_slice(&buf[..n]);
        prog.borrow_mut().got = raw.len();
        if head_end.is_none() {
            head_end = find(&raw, b"\r\n\r\n");
            if head_end.is_some() {
                set(prog, "Downloading".to_string());
            }
        }
        if let Some(he) = head_end {
            if raw.len() - (he + 4) > MAX_BODY {
                return Err("response too large".into());
            }
            if complete(&raw, he) {
                break;
            }
        } else if raw.len() > 64 * 1024 {
            return Err("bad response headers".into());
        }
    }
    let he = head_end.ok_or_else(|| "connection closed before a response".to_string())?;
    parse_response(&raw, he, &u.to_string())
}

fn find(h: &[u8], n: &[u8]) -> Option<usize> {
    h.windows(n.len()).position(|w| w == n)
}

fn headers_of(raw: &[u8], he: usize) -> (String, u16, String, Vec<(String, String)>) {
    let head = String::from_utf8_lossy(&raw[..he]).to_string();
    let mut lines = head.split("\r\n");
    let status_line = lines.next().unwrap_or("");
    let mut parts = status_line.splitn(3, ' ');
    let _ver = parts.next();
    let code = parts.next().and_then(|c| c.parse().ok()).unwrap_or(0);
    let reason = parts.next().unwrap_or("").to_string();
    let hs = lines
        .filter_map(|l| l.split_once(':').map(|(k, v)| (k.trim().to_lowercase(), v.trim().to_string())))
        .collect();
    (status_line.to_string(), code, reason, hs)
}

fn complete(raw: &[u8], he: usize) -> bool {
    let (_, code, _, hs) = headers_of(raw, he);
    if code == 204 || code == 304 || (100..200).contains(&code) {
        return true;
    }
    let body = &raw[he + 4..];
    if hs.iter().any(|(k, v)| k == "transfer-encoding" && v.to_lowercase().contains("chunked")) {
        return body.ends_with(b"0\r\n\r\n");
    }
    if let Some((_, v)) = hs.iter().find(|(k, _)| k == "content-length") {
        if let Ok(n) = v.parse::<usize>() {
            return body.len() >= n;
        }
    }
    false
}

fn parse_response(raw: &[u8], he: usize, url: &str) -> Result<Response, String> {
    let (_, status, reason, headers) = headers_of(raw, he);
    if status == 0 {
        return Err("malformed HTTP response".into());
    }
    let mut body = raw[he + 4..].to_vec();
    if headers.iter().any(|(k, v)| k == "transfer-encoding" && v.to_lowercase().contains("chunked")) {
        body = dechunk(&body);
    } else if let Some((_, v)) = headers.iter().find(|(k, _)| k == "content-length") {
        if let Ok(n) = v.parse::<usize>() {
            body.truncate(n);
        }
    }
    Ok(Response { status, reason, headers, body, url: url.to_string(), verified: false, tls: "" })
}

fn dechunk(mut b: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    loop {
        let Some(i) = find(b, b"\r\n") else { break };
        let size_str = core::str::from_utf8(&b[..i]).unwrap_or("0");
        let size = usize::from_str_radix(size_str.split(';').next().unwrap_or("0").trim(), 16).unwrap_or(0);
        b = &b[i + 2..];
        if size == 0 || b.len() < size {
            if size > 0 {
                out.extend_from_slice(b);
            }
            break;
        }
        out.extend_from_slice(&b[..size]);
        b = &b[size..];
        if b.starts_with(b"\r\n") {
            b = &b[2..];
        }
    }
    out
}
