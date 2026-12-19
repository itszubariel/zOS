use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

#[derive(Clone)]
pub struct Span {
    pub text: String,
    pub bold: bool,
    pub mono: bool,
    pub link: Option<u16>,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Para,
    Heading(u8),
    Pre,
    Rule,
    Item,
    Quote,
    Image(u16),
}

#[derive(Clone)]
pub struct Block {
    pub kind: Kind,
    pub spans: Vec<Span>,
    pub indent: u8,
    pub bullet: String,
}

#[derive(Default)]
pub struct Doc {
    pub title: String,
    pub blocks: Vec<Block>,
    pub links: Vec<String>,
    pub images: Vec<ImgRef>,
}

#[derive(Clone)]
pub struct ImgRef {
    pub url: String,
    pub w: u16,
    pub h: u16,
}

impl Doc {
    pub fn simple(title: &str, blocks: &[(Kind, &str)]) -> Doc {
        let mut d = Doc { title: title.to_string(), ..Default::default() };
        for (k, t) in blocks {
            d.blocks.push(Block { kind: *k, spans: alloc::vec![Span { text: t.to_string(), bold: false, mono: false, link: None }], indent: 0, bullet: String::new() });
        }
        d
    }
}

fn fold(c: char) -> &'static str {
    match c {
        '\u{a0}' | '\u{2002}' | '\u{2003}' | '\u{2009}' | '\u{200a}' | '\u{202f}' => " ",
        '\u{200b}' | '\u{200c}' | '\u{200d}' | '\u{feff}' | '\u{ad}' => "",
        '\u{2018}' | '\u{2019}' | '\u{201a}' | '\u{2032}' => "'",
        '\u{201c}' | '\u{201d}' | '\u{201e}' | '\u{2033}' => "\"",
        '\u{2010}' | '\u{2011}' | '\u{2012}' | '\u{2013}' | '\u{2014}' | '\u{2015}' | '\u{2212}' => "-",
        '\u{2026}' => "...",
        '\u{2022}' | '\u{b7}' | '\u{25cf}' | '\u{25aa}' => "*",
        '\u{a9}' => "(c)",
        '\u{ae}' => "(R)",
        '\u{2122}' => "(TM)",
        '\u{ab}' => "<<",
        '\u{bb}' => ">>",
        '\u{d7}' => "x",
        '\u{2192}' => "->",
        '\u{2190}' => "<-",
        '\u{20ac}' => "EUR",
        '\u{a3}' => "GBP",
        '\u{b0}' => "deg",
        'À'..='Å' => "A", 'à'..='å' => "a", 'Ç' => "C", 'ç' => "c",
        'È'..='Ë' => "E", 'è'..='ë' => "e", 'Ì'..='Ï' => "I", 'ì'..='ï' => "i",
        'Ñ' => "N", 'ñ' => "n", 'Ò'..='Ö' | 'Ø' => "O", 'ò'..='ö' | 'ø' => "o",
        'Ù'..='Ü' => "U", 'ù'..='ü' => "u", 'Ý' => "Y", 'ý' | 'ÿ' => "y", 'ß' => "ss",
        'Æ' => "AE", 'æ' => "ae", 'Œ' => "OE", 'œ' => "oe",
        _ => "?",
    }
}

pub fn ascii(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        if c.is_ascii() {
            if c == '\r' || (c.is_control() && c != '\n' && c != '\t') {
                continue;
            }
            o.push(c);
        } else {
            o.push_str(fold(c));
        }
    }
    o
}

fn entity(name: &str) -> Option<char> {
    Some(match name {
        "amp" => '&', "lt" => '<', "gt" => '>', "quot" => '"', "apos" => '\'', "nbsp" => ' ',
        "copy" => '\u{a9}', "reg" => '\u{ae}', "trade" => '\u{2122}', "mdash" => '\u{2014}', "ndash" => '\u{2013}',
        "hellip" => '\u{2026}', "lsquo" => '\u{2018}', "rsquo" => '\u{2019}', "ldquo" => '\u{201c}', "rdquo" => '\u{201d}',
        "bull" => '\u{2022}', "middot" => '\u{b7}', "laquo" => '\u{ab}', "raquo" => '\u{bb}', "times" => '\u{d7}',
        "rarr" => '\u{2192}', "larr" => '\u{2190}', "euro" => '\u{20ac}', "pound" => '\u{a3}', "deg" => '\u{b0}',
        "eacute" => 'é', "egrave" => 'è', "aacute" => 'á', "agrave" => 'à', "uuml" => 'ü', "ouml" => 'ö', "auml" => 'ä',
        _ => return None,
    })
}

pub fn decode_entities(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let end = rest.find(';').filter(|&e| e <= 10);
        let mut done = false;
        if let Some(e) = end {
            let name = &rest[1..e];
            let ch = if let Some(num) = name.strip_prefix('#') {
                let v = if let Some(h) = num.strip_prefix('x').or_else(|| num.strip_prefix('X')) { u32::from_str_radix(h, 16).ok() } else { num.parse().ok() };
                v.and_then(char::from_u32)
            } else {
                entity(name)
            };
            if let Some(c) = ch {
                out.push(c);
                rest = &rest[e + 1..];
                done = true;
            }
        }
        if !done {
            out.push('&');
            rest = &rest[1..];
        }
    }
    out.push_str(rest);
    out
}

struct B {
    doc: Doc,
    cur: Vec<Span>,
    bold: u32,
    mono: u32,
    link: Option<u16>,
    pre: u32,
    heading: Option<u8>,
    lists: Vec<(bool, u32)>,
    quote: u32,
    item: Option<String>,
    in_title: bool,
    skip: Option<(String, u32)>,
    base: String,
}

fn attr(attrs: &str, name: &str) -> Option<String> {
    let lower = attrs.to_ascii_lowercase();
    let mut from = 0;
    while let Some(p) = lower[from..].find(name) {
        let s = from + p;
        let before_ok = s == 0 || !lower.as_bytes()[s - 1].is_ascii_alphanumeric() && lower.as_bytes()[s - 1] != b'-';
        let after = &attrs[s + name.len()..];
        let t = after.trim_start();
        if before_ok && t.starts_with('=') {
            let v = t[1..].trim_start();
            let val = if let Some(r) = v.strip_prefix('"') {
                r.split('"').next().unwrap_or("")
            } else if let Some(r) = v.strip_prefix('\'') {
                r.split('\'').next().unwrap_or("")
            } else {
                v.split(|c: char| c.is_whitespace() || c == '>').next().unwrap_or("")
            };
            return Some(decode_entities(val));
        }
        from = s + name.len();
    }
    None
}

impl B {
    fn flush(&mut self) {
        while self.cur.first().map(|s| s.text.trim().is_empty() && !s.text.contains('\n')).unwrap_or(false) {
            self.cur.remove(0);
        }
        while self.cur.last().map(|s| s.text.trim().is_empty() && !s.text.contains('\n')).unwrap_or(false) {
            self.cur.pop();
        }
        if self.pre == 0 {
            if let Some(f) = self.cur.first_mut() {
                f.text = f.text.trim_start().to_string();
            }
            if let Some(l) = self.cur.last_mut() {
                l.text = l.text.trim_end().to_string();
            }
        }
        let spans = core::mem::take(&mut self.cur);
        let item = self.item.take();
        if spans.is_empty() && item.is_none() {
            return;
        }
        if spans.is_empty() {
            self.item = item;
            return;
        }
        let kind = if let Some(h) = self.heading {
            Kind::Heading(h)
        } else if self.pre > 0 {
            Kind::Pre
        } else if item.is_some() {
            Kind::Item
        } else if self.quote > 0 {
            Kind::Quote
        } else {
            Kind::Para
        };
        self.doc.blocks.push(Block { kind, spans, indent: (self.lists.len() as u8).min(6) + self.quote.min(3) as u8, bullet: item.unwrap_or_default() });
    }

    fn push_text(&mut self, t: &str) {
        if t.is_empty() {
            return;
        }
        let bold = self.bold > 0 || self.heading.is_some();
        let mono = self.mono > 0 || self.pre > 0;
        let link = self.link;
        if let Some(l) = self.cur.last_mut() {
            if l.bold == bold && l.mono == mono && l.link == link {
                l.text.push_str(t);
                return;
            }
        }
        self.cur.push(Span { text: t.to_string(), bold, mono, link });
    }

    fn text(&mut self, raw: &str) {
        if self.skip.is_some() {
            return;
        }
        let t = ascii(&decode_entities(raw));
        if self.in_title {
            self.doc.title.push_str(&t.split_whitespace().collect::<Vec<_>>().join(" "));
            self.doc.title.push(' ');
            return;
        }
        if self.pre > 0 {
            self.push_text(&t);
            return;
        }
        let mut out = String::with_capacity(t.len());
        let mut last_space = self.cur.last().map(|s| s.text.ends_with(' ') || s.text.ends_with('\n')).unwrap_or(true);
        for c in t.chars() {
            if c.is_whitespace() {
                if !last_space {
                    out.push(' ');
                    last_space = true;
                }
            } else {
                out.push(c);
                last_space = false;
            }
        }
        self.push_text(&out);
    }

    fn open(&mut self, name: &str, attrs: &str) {
        if let Some((n, d)) = self.skip.as_mut() {
            if n == name {
                *d += 1;
            }
            return;
        }
        match name {
            "head" | "script" | "style" | "noscript" | "svg" | "canvas" | "iframe" | "object" | "template" | "select" | "textarea" | "button" => {
                if name != "head" {
                    self.skip = Some((name.to_string(), 1));
                }
            }
            "title" => self.in_title = true,
            "p" | "div" | "section" | "article" | "header" | "footer" | "nav" | "main" | "aside" | "form" | "fieldset" | "table" | "tr" | "thead" | "tbody" | "tfoot" | "figure" | "figcaption" | "address" | "dl" | "dt" | "dd" | "details" | "summary" | "caption" => self.flush(),
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                self.flush();
                self.heading = Some(name.as_bytes()[1] - b'0');
            }
            "ul" | "ol" => {
                self.flush();
                self.lists.push((name == "ol", 0));
            }
            "li" => {
                self.flush();
                let b = match self.lists.last_mut() {
                    Some((true, n)) => {
                        *n += 1;
                        format!("{}.", n)
                    }
                    _ => "*".to_string(),
                };
                self.item = Some(b);
            }
            "pre" => {
                self.flush();
                self.pre += 1;
            }
            "blockquote" => {
                self.flush();
                self.quote += 1;
            }
            "hr" => {
                self.flush();
                self.doc.blocks.push(Block { kind: Kind::Rule, spans: Vec::new(), indent: 0, bullet: String::new() });
            }
            "br" => {
                if self.pre > 0 || !self.cur.is_empty() {
                    self.push_text("\n");
                }
            }
            "td" | "th" => {
                if !self.cur.is_empty() {
                    self.push_text("   ");
                }
            }
            "b" | "strong" => self.bold += 1,
            "code" | "tt" | "kbd" | "samp" | "var" => self.mono += 1,
            "a" => {
                if let Some(h) = attr(attrs, "href") {
                    let h = h.trim();
                    if !h.is_empty() && !h.starts_with("javascript:") && !h.starts_with("mailto:") && !h.starts_with('#') {
                        let full = crate::net::url::join(&self.base, h);
                        self.doc.links.push(full);
                        self.link = Some((self.doc.links.len() - 1) as u16);
                    }
                }
            }
            "img" => {
                let alt = attr(attrs, "alt").map(|a| ascii(&a).trim().to_string()).unwrap_or_default();
                let src = attr(attrs, "src").unwrap_or_default();
                let src = src.trim();
                let lower = src.to_ascii_lowercase();
                let usable = !src.is_empty()
                    && !lower.starts_with("data:")
                    && !lower.contains(".svg")
                    && !lower.contains(".gif")
                    && !lower.contains(".webp")
                    && !lower.contains(".avif")
                    && self.doc.images.len() < 40;
                let num = |n: &str| attr(attrs, n).and_then(|v| v.trim().trim_end_matches("px").parse::<u16>().ok()).unwrap_or(0);
                if usable {
                    self.flush();
                    let url = crate::net::url::join(&self.base, src);
                    let id = self.doc.images.len() as u16;
                    self.doc.images.push(ImgRef { url, w: num("width"), h: num("height") });
                    self.doc.blocks.push(Block {
                        kind: Kind::Image(id),
                        spans: alloc::vec![Span { text: alt, bold: false, mono: false, link: self.link }],
                        indent: self.quote.min(6) as u8,
                        bullet: String::new(),
                    });
                } else if !alt.is_empty() {
                    self.push_text(&format!("[{}]", alt));
                }
            }
            _ => {}
        }
    }

    fn close(&mut self, name: &str) {
        if let Some((n, d)) = self.skip.as_mut() {
            if n == name {
                *d -= 1;
                if *d == 0 {
                    self.skip = None;
                }
            }
            return;
        }
        match name {
            "title" => self.in_title = false,
            "p" | "div" | "section" | "article" | "header" | "footer" | "nav" | "main" | "aside" | "form" | "fieldset" | "table" | "tr" | "thead" | "tbody" | "tfoot" | "figure" | "figcaption" | "address" | "dl" | "dt" | "dd" | "details" | "summary" | "caption" | "li" => self.flush(),
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                self.flush();
                self.heading = None;
            }
            "ul" | "ol" => {
                self.flush();
                self.lists.pop();
            }
            "pre" => {
                self.flush();
                self.pre = self.pre.saturating_sub(1);
            }
            "blockquote" => {
                self.flush();
                self.quote = self.quote.saturating_sub(1);
            }
            "b" | "strong" => self.bold = self.bold.saturating_sub(1),
            "code" | "tt" | "kbd" | "samp" | "var" => self.mono = self.mono.saturating_sub(1),
            "a" => self.link = None,
            _ => {}
        }
    }
}

fn find_ci(h: &[u8], from: usize, needle: &[u8]) -> Option<usize> {
    if from >= h.len() {
        return None;
    }
    h[from..].windows(needle.len()).position(|w| w.eq_ignore_ascii_case(needle)).map(|p| p + from)
}

pub fn parse(html: &str, base: &str) -> Doc {
    let mut b = B { doc: Doc::default(), cur: Vec::new(), bold: 0, mono: 0, link: None, pre: 0, heading: None, lists: Vec::new(), quote: 0, item: None, in_title: false, skip: None, base: base.to_string() };
    let s = html.as_bytes();
    let mut i = 0;
    while i < s.len() {
        if s[i] == b'<' {
            if s[i..].starts_with(b"<!--") {
                i = find_ci(s, i + 4, b"-->").map(|p| p + 3).unwrap_or(s.len());
                continue;
            }
            let next = s.get(i + 1).copied().unwrap_or(0);
            if next == b'!' || next == b'?' {
                i = s[i..].iter().position(|&c| c == b'>').map(|p| i + p + 1).unwrap_or(s.len());
                continue;
            }
            let closing = next == b'/';
            let name_start = if closing { i + 2 } else { i + 1 };
            if s.get(name_start).map(|c| c.is_ascii_alphabetic()).unwrap_or(false) {
                let mut j = name_start;
                while j < s.len() && (s[j].is_ascii_alphanumeric() || s[j] == b'-' || s[j] == b':') {
                    j += 1;
                }
                let name = core::str::from_utf8(&s[name_start..j]).unwrap_or("").to_ascii_lowercase();
                let mut k = j;
                let mut q: Option<u8> = None;
                while k < s.len() {
                    match (q, s[k]) {
                        (None, b'>') => break,
                        (None, c @ (b'"' | b'\'')) => q = Some(c),
                        (Some(c), x) if x == c => q = None,
                        _ => {}
                    }
                    k += 1;
                }
                let attrs = core::str::from_utf8(&s[j..k.min(s.len())]).unwrap_or("");
                i = (k + 1).min(s.len());
                if closing {
                    b.close(&name);
                } else {
                    b.open(&name, attrs);
                    if b.skip.is_none() && (name == "script" || name == "style") {
                    }
                    if matches!(name.as_str(), "script" | "style" | "textarea") && b.skip.is_some() {
                        let end_tag = format!("</{}", name);
                        i = find_ci(s, i, end_tag.as_bytes()).unwrap_or(s.len());
                    }
                }
                continue;
            }
        }
        let start = i;
        i += 1;
        while i < s.len() && s[i] != b'<' {
            i += 1;
        }
        let text = String::from_utf8_lossy(&s[start..i]);
        b.text(&text);
    }
    b.flush();
    b.doc.title = b.doc.title.trim().to_string();
    b.doc
}
