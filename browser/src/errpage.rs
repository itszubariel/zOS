use alloc::format;
use alloc::string::{String, ToString};

#[derive(Clone, Copy, PartialEq)]
pub enum Failure {
    Offline,
    Dns,
    Timeout,
    Refused,
    Tls,
    Certificate,
    Redirects,
    TooLarge,
    BadUrl,
    Other,
}

pub fn classify(err: &str) -> Failure {
    let e = err.to_ascii_lowercase();
    if e.contains("no network adapter") || e.contains("not configured yet") {
        Failure::Offline
    } else if e.starts_with("dns:") {
        Failure::Dns
    } else if e.starts_with("tls certificate:") {
        Failure::Certificate
    } else if e.contains("tls") {
        Failure::Tls
    } else if e.contains("timed out") {
        Failure::Timeout
    } else if e.contains("refused") || e.contains("connection closed") || e.starts_with("connect:") {
        Failure::Refused
    } else if e.contains("redirects") {
        Failure::Redirects
    } else if e.contains("too large") {
        Failure::TooLarge
    } else if e.contains("unsupported scheme") || e.contains("empty host") {
        Failure::BadUrl
    } else {
        Failure::Other
    }
}

pub fn offers_http_fallback(err: &str) -> bool {
    matches!(classify(err), Failure::Tls | Failure::Refused | Failure::Timeout)
}

fn escape(s: &str) -> String {
    let mut o = String::new();
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            _ => o.push(c),
        }
    }
    o
}

fn host_of(url: &str) -> &str {
    let rest = url.split("://").nth(1).unwrap_or(url);
    rest.split(['/', '?', '#']).next().unwrap_or(rest)
}

pub fn page(url: &str, err: &str, earlier: Option<&str>, search: &str) -> String {
    let kind = classify(err);
    let host = host_of(url);
    let https = url.starts_with("https://");
    let (title, why): (&str, String) = match kind {
        Failure::Offline => ("You're offline", "zOS has no working network connection yet.".to_string()),
        Failure::Dns => ("Can't find that site", format!("There is no address for {}. The name may be misspelled, or the site may not exist.", host)),
        Failure::Timeout => ("The site took too long to answer", format!("{} did not respond in time. It may be down, slow, or blocking this kind of client.", host)),
        Failure::Refused => ("The site closed the connection", format!("{} refused or dropped the connection before answering.", host)),
        Failure::Tls => ("Couldn't make a secure connection", format!("The secure handshake with {} failed. zOS speaks TLS 1.3 only, so servers that need another version or cipher can't be reached.", host)),
        Failure::Certificate => ("This site's identity can't be verified", format!("The secure connection to {} was refused because {}.", host, err.trim_start_matches("TLS certificate: "))),
        Failure::Redirects => ("Too many redirects", format!("{} keeps sending the browser somewhere else.", host)),
        Failure::TooLarge => ("That page is too big", "zOS stops at 8 MB per page to protect its memory.".to_string()),
        Failure::BadUrl => ("That address doesn't look right", "Check the address for typos.".to_string()),
        Failure::Other => ("This page can't be loaded", format!("Something went wrong while talking to {}.", host)),
    };
    let mut h = String::new();
    h.push_str(&format!("<title>{}</title><h2>{}</h2><p>{}</p>", escape(title), escape(title), escape(&why)));
    h.push_str("<h3>What you can try</h3><ul>");
    if kind == Failure::Offline {
        h.push_str("<li>Open the Terminal and run <code>ifconfig</code> to see whether an address was assigned.</li>");
        h.push_str("<li>Under QEMU the network is on by default; make sure the VM was not started with <code>-nic none</code>.</li>");
    }
    if !matches!(kind, Failure::Offline | Failure::BadUrl | Failure::Redirects | Failure::TooLarge) {
        h.push_str(&format!("<li><a href=\"{}\">Try again</a></li>", escape(url)));
    }
    if https && kind == Failure::Certificate {
        h.push_str(&format!("<li><a href=\"about:insecure?{}\">Continue anyway</a> (the connection is encrypted but you cannot be sure who is on the other end)</li>", escape(url)));
    }
    if https && matches!(kind, Failure::Tls | Failure::Refused | Failure::Timeout) {
        let plain = format!("http://{}", &url["https://".len()..]);
        h.push_str(&format!("<li><a href=\"{}\">Try it without encryption</a> (plain http: anyone on the network can read it)</li>", escape(&plain)));
    }
    if kind == Failure::Dns && !host.is_empty() {
        h.push_str(&format!("<li><a href=\"{}{}\">Search for {}</a></li>", escape(search), escape(host), escape(host)));
    }
    h.push_str("<li><a href=\"about:home\">Go to the start page</a></li></ul>");
    h.push_str("<hr><p>");
    if let Some(e) = earlier {
        h.push_str(&format!("First attempt (https): {}<br>Second attempt (http, which the site may send back to https): {}<br>{}</p>", escape(e), escape(err), escape(url)));
    } else {
        h.push_str(&format!("Details: {}<br>{}</p>", escape(err), escape(url)));
    }
    h
}
