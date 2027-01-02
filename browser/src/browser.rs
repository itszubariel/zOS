use super::errpage;
use super::html::{self, Block, Doc, FieldKind, GridKind, Kind, NO_FORM};
use super::imgdec::{self, Bitmap};
use kernel::drivers::keyboard::{Key, KeyEvent};
use gfx::{self, font, Canvas};
use wm::app::{App, MouseEv, MouseKind};
use wm::col;
use net::http::{self, Progress};
use alloc::format;
use alloc::rc::Rc;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

const TOOL_H: i32 = 48;
const STATUS_H: i32 = 24;
const SEARCH: &str = "https://search.marginalia.nu/search?query=";

enum Img {
    Queued,
    Loading(Progress),
    Ready(Bitmap),
    Failed,
}

#[derive(Clone)]
struct FieldVal {
    text: String,
    checked: bool,
}

struct Entry {
    url: String,
    doc: Rc<Doc>,
    scroll: i32,
    imgs: Vec<Img>,
    error: bool,
    verified: bool,
    tls: &'static str,
    vals: Vec<FieldVal>,
    post: Option<Vec<u8>>,
    src: Option<Rc<Source>>,
}

struct Source {
    text: String,
    url: String,
    sheets: Vec<(String, String)>,
    note: Option<String>,
}

fn initial_vals(doc: &Doc) -> Vec<FieldVal> {
    doc.fields.iter().map(|f| FieldVal { text: f.value.clone(), checked: f.checked }).collect()
}

struct Styles {
    url: String,
    text: String,
    note: Option<String>,
    verified: bool,
    tls: &'static str,
    replace: bool,
    post: Option<Vec<u8>>,
    progs: Vec<Progress>,
    texts: Vec<Option<String>>,
    media: Vec<String>,
    started: u64,
}

impl Drop for Styles {
    fn drop(&mut self) {
        for p in &self.progs {
            http::cancel(p);
        }
    }
}

struct Run {
    x: i32,
    w: i32,
    text: String,
    bold: bool,
    mono: bool,
    size: u16,
    link: Option<u16>,
    dim: bool,
    color: Option<u32>,
    bg: Option<u32>,
}
#[derive(Default)]
struct Line {
    y: i32,
    h: i32,
    runs: Vec<Run>,
    rule: Option<(i32, i32)>,
    pre_bg: Option<(i32, i32)>,
    bar: Option<i32>,
    bullet: Option<(i32, String)>,
    image: Option<(Vec<u32>, i32, i32, i32)>,
    bgbox: Option<(i32, i32, u32)>,
    frame: Option<(i32, i32)>,
    fields: Vec<FieldBox>,
}
struct FieldBox {
    id: u16,
    x: i32,
    w: i32,
    h: i32,
}
const CELL_PAD: i32 = 6;

struct Layout {
    page_bg: Option<u32>,
    text: Option<u32>,
    width: i32,
    lines: Vec<Line>,
    height: i32,
}

fn align_line(l: &mut Line, x0: i32, xmax: i32, a: crate::css::Align, kind: Kind) {
    if a == crate::css::Align::Left || matches!(kind, Kind::Item | Kind::Pre) {
        return;
    }
    let (Some(f), Some(e)) = (l.runs.first(), l.runs.last()) else { return };
    let used = e.x + e.w - f.x;
    let room = xmax - x0 - used;
    if room <= 0 {
        return;
    }
    let shift = if a == crate::css::Align::Center { room / 2 } else { room };
    for r in l.runs.iter_mut() {
        r.x += shift;
    }
}

struct Load {
    prog: Progress,
    post: Option<Vec<u8>>,
    url: String,
    fallback: Option<String>,
    earlier: Option<String>,
    replace: bool,
}

impl Drop for Load {
    fn drop(&mut self) {
        http::cancel(&self.prog);
    }
}

pub struct Browser {
    entries: Vec<Entry>,
    idx: usize,
    input: String,
    cursor: usize,
    editing: bool,
    sel_all: bool,
    loading: Option<Load>,
    status: String,
    scroll: i32,
    layout: Option<Layout>,
    mx: i32,
    my: i32,
    hover: Option<u16>,
    view_h: i32,
    now: u64,
    focus: Option<u16>,
    styles: Option<Styles>,
    pending_post: Option<Vec<u8>>,
    win_w: i32,
}

const HOME: &str = "<h1>zOS Browser</h1>\
<p>Type a web address or a search in the bar above, then press Enter. Press Ctrl+L to jump to the bar.</p>\
<h3>Try these</h3><ul>\
<li><a href=\"https://news.ycombinator.com\">Hacker News</a> - tech news</li>\
<li><a href=\"https://text.npr.org\">text.npr.org</a> - news, text only</li>\
<li><a href=\"https://lite.cnn.com\">lite.cnn.com</a> - lightweight CNN</li>\
<li><a href=\"https://en.wikipedia.org/wiki/Special:Random\">Wikipedia</a> - a random article</li>\
<li><a href=\"https://search.marginalia.nu\">Marginalia</a> - search the small web</li>\
<li><a href=\"http://info.cern.ch\">info.cern.ch</a> - the very first website</li>\
<li><a href=\"http://example.com\">example.com</a> - the classic example page</li>\
<li><a href=\"https://zosrs.com/start\">zosrs.com/start</a> - the zOS project start page</li></ul>\
<hr><p>This is a small reader-style browser: it shows text, headings, lists, links, tables and simple flex and grid layouts. It applies a small part of CSS (colours, backgrounds, sizes, alignment, including linked stylesheets) and fills in simple forms, but it has no JavaScript. Press Esc to stop a page that is loading. HTTPS uses TLS 1.3, or TLS 1.2 for servers that do not speak 1.3, and certificates are checked against the Mozilla root list; a site that fails the check gets a warning page.</p>";

fn encode(q: &str) -> String {
    let mut o = String::new();
    for b in q.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => o.push(b as char),
            b' ' => o.push('+'),
            _ => o.push_str(&format!("%{:02X}", b)),
        }
    }
    o
}

impl Browser {
    fn media_env(&self) -> crate::css::Env {
        crate::css::Env::new(self.win_w, crate::css::luminance(col::win()) < 128)
    }

    fn reparse_if_needed(&mut self, w: i32) {
        self.win_w = w;
        let Some(e) = self.entries.get(self.idx) else { return };
        let Some(src) = e.src.clone() else { return };
        let old = e.doc.media_w;
        if old == w || !e.doc.media_breaks.iter().any(|&b| (old >= b) != (w >= b) || (old > b) != (w > b)) {
            return;
        }
        let d = Self::html_doc(html::parse_with(&src.text, &src.url, &src.sheets, self.media_env()), src.note.clone());
        let e = &mut self.entries[self.idx];
        let same_fields = d.fields.len() == e.doc.fields.len();
        let same_images = d.images.len() == e.doc.images.len() && d.images.iter().zip(e.doc.images.iter()).all(|(a, b)| a.url == b.url);
        if !same_fields {
            e.vals = initial_vals(&d);
            self.focus = None;
        }
        if !same_images {
            e.imgs = (0..d.images.len()).map(|_| Img::Queued).collect();
        }
        e.doc = Rc::new(d);
        self.layout = None;
    }

    pub fn new(arg: Option<String>) -> Browser {
        let mut b = Browser {
            entries: Vec::new(),
            idx: 0,
            input: String::new(),
            cursor: 0,
            editing: false,
            sel_all: false,
            loading: None,
            status: String::new(),
            scroll: 0,
            layout: None,
            mx: -1,
            my: -1,
            hover: None,
            view_h: 400,
            now: 0,
            focus: None,
            styles: None,
            pending_post: None,
            win_w: 900,
        };
        b.home();
        if let Some(a) = arg {
            if !a.trim().is_empty() {
                b.go(&a);
            }
        }
        b
    }

    fn home(&mut self) {
        let doc = Rc::new(html::parse(HOME, "about:home", crate::css::Env::new(900, true)));
        self.push_entry("about:home".to_string(), doc);
        self.input.clear();
        self.cursor = 0;
        self.editing = false;
    }

    fn push_entry(&mut self, url: String, doc: Rc<Doc>) {
        if !self.entries.is_empty() {
            self.entries[self.idx].scroll = self.scroll;
            self.entries.truncate(self.idx + 1);
        }
        let imgs = (0..doc.images.len()).map(|_| Img::Queued).collect();
        let vals = initial_vals(&doc);
        self.entries.push(Entry { url, doc, scroll: 0, imgs, error: false, verified: false, tls: "", vals, post: self.pending_post.take(), src: None });
        self.idx = self.entries.len() - 1;
        self.scroll = 0;
        self.layout = None;
        self.focus = None;
    }

    fn place(&mut self, url: String, doc: Rc<Doc>, error: bool, replace: bool) {
        if replace && !self.entries.is_empty() {
            let imgs = (0..doc.images.len()).map(|_| Img::Queued).collect();
            let vals = initial_vals(&doc);
            self.entries[self.idx] = Entry { url, doc, scroll: self.scroll, imgs, error, verified: false, tls: "", vals, post: self.pending_post.take(), src: None };
            self.layout = None;
            self.focus = None;
        } else {
            self.push_entry(url, doc);
            self.entries[self.idx].error = error;
        }
    }

    fn start(&mut self, url: String, fallback: Option<String>, replace: bool, insecure: bool) {
        self.start_req(url, fallback, replace, insecure, None);
    }

    fn start_req(&mut self, url: String, fallback: Option<String>, replace: bool, insecure: bool, post: Option<Vec<u8>>) {
        self.input = url.clone();
        self.cursor = self.input.len();
        self.editing = false;
        self.styles = None;
        self.status = "Loading".to_string();
        let prog = match &post {
            Some(body) => http::post_form(&url, insecure, body.clone()),
            None => http::fetch_with(&url, insecure),
        };
        self.loading = Some(Load { prog, post, url, fallback, earlier: None, replace });
    }

    fn cancel(&mut self) {
        let styling = self.styles.take().is_some();
        if self.loading.take().is_none() && !styling {
            return;
        }
        self.input = match self.entries.get(self.idx) {
            Some(e) if e.url != "about:home" => e.url.clone(),
            _ => String::new(),
        };
        self.cursor = self.input.len();
        self.status = "Stopped".to_string();
    }

    fn go(&mut self, target: &str) {
        let t = target.trim();
        if t.is_empty() {
            return;
        }
        if t == "about:home" {
            return self.home();
        }
        if let Some(u) = t.strip_prefix("about:insecure?") {
            return self.start(u.to_string(), None, false, true);
        }
        let (url, fallback) = if t.contains("://") {
            (t.to_string(), None)
        } else if !t.contains(' ') && (t.contains('.') || t.starts_with("localhost")) {
            (format!("https://{}", t), Some(format!("http://{}", t)))
        } else {
            (format!("{}{}", SEARCH, encode(t)), None)
        };
        let replace = self.entries.get(self.idx).map(|e| e.error && e.url == url).unwrap_or(false);
        self.start(url, fallback, replace, false);
    }

    fn reload(&mut self) {
        let Some(e) = self.entries.get(self.idx) else { return };
        if e.url == "about:home" {
            return;
        }
        let u = e.url.clone();
        self.entries[self.idx].scroll = self.scroll;
        let insecure = self.entries[self.idx].url.starts_with("https://") && !self.entries[self.idx].verified;
        let post = self.entries[self.idx].post.clone();
        self.start_req(u, None, true, insecure, post);
    }

    fn back(&mut self) {
        if self.idx > 0 {
            self.entries[self.idx].scroll = self.scroll;
            self.idx -= 1;
            self.show_current();
        }
    }
    fn forward(&mut self) {
        if self.idx + 1 < self.entries.len() {
            self.entries[self.idx].scroll = self.scroll;
            self.idx += 1;
            self.show_current();
        }
    }
    fn show_current(&mut self) {
        self.hover = None;
        self.loading = None;
        self.styles = None;
        self.focus = None;
        self.scroll = self.entries[self.idx].scroll;
        self.layout = None;
        let u = &self.entries[self.idx].url;
        self.input = if u == "about:home" { String::new() } else { u.clone() };
        self.cursor = self.input.len();
        self.status.clear();
    }

    fn finish(&mut self, url: String, res: Result<http::Response, String>, replace: bool, earlier: Option<String>) {
        self.hover = None;
        let mut error = false;
        let mut verified = false;
        let mut tls = "";
        let mut keep_src: Option<Rc<Source>> = None;
        let doc = match res {
            Err(e) => {
                if e == http::CANCELLED {
                    return;
                }
                error = true;
                html::parse(&errpage::page(&url, &e, earlier.as_deref(), SEARCH), "about:error", crate::css::Env::new(900, true))
            }
            Ok(r) => {
                verified = r.verified;
                tls = r.tls;
                let ct = r.header("content-type").unwrap_or("").to_lowercase();
                let status_note = if r.status >= 400 { Some(format!("The server answered {} {}", r.status, r.reason)) } else { None };
                let is_html = ct.contains("html") || (ct.is_empty() && r.body.starts_with(b"<"));
                let direct = if ct.starts_with("image/") { imgdec::decode(&r.body, col::win()) } else { None };
                if let Some(bm) = direct {
                    let mut d = Doc::default();
                    d.title = r.url.rsplit('/').next().unwrap_or("image").to_string();
                    d.images.push(html::ImgRef { url: r.url.clone(), w: 0, h: 0 });
                    d.blocks.push(html::Block::plain(Kind::Image(0), alloc::vec![html::Span { text: String::new(), bold: false, mono: false, link: None, color: None, size: None }], 0, String::new()));
                    self.place(r.url.clone(), Rc::new(d), false, replace);
                    self.entries[self.idx].verified = verified;
                    self.entries[self.idx].tls = tls;
                    self.entries[self.idx].imgs[0] = Img::Ready(bm);
                    self.status.clear();
                    return;
                }
                if is_html {
                    let text = String::from_utf8_lossy(&r.body).to_string();
                    let d = html::parse(&text, &r.url, self.media_env());
                    if !d.sheets.is_empty() {
                        let progs: Vec<Progress> = d.sheets.iter().map(|u| http::fetch(u)).collect();
                        let texts = alloc::vec![None; progs.len()];
                        self.styles = Some(Styles { url: url.clone(), text, note: status_note, verified, tls, replace, post: self.pending_post.take(), progs, texts, media: d.sheet_media.clone(), started: self.now });
                        self.status = "Loading styles".to_string();
                        return;
                    }
                    if !d.media_breaks.is_empty() {
                        keep_src = Some(Rc::new(Source { text, url: r.url.clone(), sheets: Vec::new(), note: status_note.clone() }));
                    }
                    Self::html_doc(d, status_note)
                } else if ct.starts_with("text/") || ct.contains("json") || ct.contains("xml") {
                    let text = html::ascii(&String::from_utf8_lossy(&r.body));
                    Doc::simple(&r.url, &[(Kind::Pre, &text)])
                } else {
                    Doc::simple(
                        "Download",
                        &[
                            (Kind::Heading(2), "This file type can't be displayed"),
                            (Kind::Para, &format!("{}  ({} bytes)", if ct.is_empty() { "unknown type" } else { &ct }, r.body.len())),
                            (Kind::Para, &r.url),
                        ],
                    )
                }
            }
        };
        self.place(url, Rc::new(doc), error, replace);
        self.entries[self.idx].src = keep_src;
        self.entries[self.idx].verified = verified;
        self.entries[self.idx].tls = tls;
        self.status.clear();
    }

    fn html_doc(mut d: Doc, note: Option<String>) -> Doc {
        if d.blocks.is_empty() {
            d = Doc::simple("Empty page", &[(Kind::Para, "This page has no readable text.")]);
        }
        if let Some(n) = note {
            d.blocks.insert(0, html::Block::plain(Kind::Para, alloc::vec![html::Span { text: n, bold: true, mono: false, link: None, color: None, size: None }], 0, String::new()));
        }
        d
    }

    fn do_layout(doc: &Doc, width: i32, imgs: &[Img]) -> Layout {
        let cw = (width - 40).clamp(120, 840);
        let left = (width - cw) / 2;
        let mut lines: Vec<Line> = Vec::new();
        let y = Self::flow(doc, &doc.blocks, left, left + cw, 18, &mut lines, imgs, 0);
        Layout { page_bg: doc.bg, text: doc.text, width, lines, height: y + 24 }
    }

    fn flow(doc: &Doc, blocks: &[Block], left: i32, xmax_all: i32, y0: i32, lines: &mut Vec<Line>, imgs: &[Img], depth: u8) -> i32 {
        let mut y = y0;
        let mut field_row: Option<usize> = None;
        let compact = depth > 0;
        for (bi, b) in blocks.iter().enumerate() {
            if !matches!(b.kind, Kind::Field(_)) && !b.label {
                field_row = None;
            }
            if b.label {
                if let Some(li) = field_row {
                    let text: String = b.spans.iter().map(|s| s.text.as_str()).collect::<Vec<_>>().join("");
                    let text = text.trim().to_string();
                    let first = b.spans.first();
                    let bold = first.map(|s| s.bold).unwrap_or(false);
                    let tw = gfx::text_width_sz(&text, 16, bold);
                    let ln = &mut lines[li];
                    let right = ln.fields.iter().map(|f| f.x + f.w).chain(ln.runs.iter().map(|r| r.x + r.w)).max().unwrap_or(left);
                    if !text.is_empty() && right + 8 + tw <= xmax_all {
                        ln.runs.push(Run { x: right + 8, w: tw, text, bold, mono: false, size: 16, link: first.and_then(|s| s.link), dim: false, color: first.and_then(|s| s.color), bg: b.bg });
                        let nh = ln.h.max(22);
                        y += nh - ln.h;
                        ln.h = nh;
                        continue;
                    }
                }
            }
            if let Kind::Field(id) = b.kind {
                let f = &doc.fields[id as usize];
                let x0 = left + b.indent as i32 * 22;
                let room = (xmax_all - x0).max(160);
                let (w, h) = match Self::field_wh(f, room) {
                    Some(v) => v,
                    None => continue,
                };
                if f.inline {
                    if let Some(li) = field_row {
                        let ln = &mut lines[li];
                        let lastx = ln.fields.iter().map(|fb| fb.x + fb.w).chain(ln.runs.iter().map(|r| r.x + r.w)).max().unwrap_or(x0);
                        if lastx + 10 + w <= xmax_all {
                            ln.fields.push(FieldBox { id, x: lastx + 10, w, h });
                            if h > ln.h {
                                y += h - ln.h;
                                ln.h = h;
                            }
                            continue;
                        }
                    }
                }
                lines.push(Line { y, h, fields: alloc::vec![FieldBox { id, x: x0, w, h }], ..Default::default() });
                field_row = Some(lines.len() - 1);
                y += h + 10;
                continue;
            }
            if let Kind::Image(id) = b.kind {
                let alt = b.spans.first().map(|s| s.text.clone()).unwrap_or_default();
                let link = b.spans.first().and_then(|s| s.link);
                let x0 = left + b.indent as i32 * 22;
                if let (Some(Img::Ready(bm)), Some(r)) = (imgs.get(id as usize), doc.images.get(id as usize)) {
                    let mut dw = if r.w > 0 { r.w as i32 } else { bm.w };
                    dw = dw.min(xmax_all - x0).max(1);
                    let dh = (bm.h * dw / bm.w).max(1);
                    let px: Vec<u32> = if dw == bm.w {
                        bm.px.clone()
                    } else {
                        let mut v = Vec::with_capacity((dw * dh) as usize);
                        for j in 0..dh {
                            let sy = (j * bm.h / dh).min(bm.h - 1);
                            for i in 0..dw {
                                v.push(bm.px[(sy * bm.w + (i * bm.w / dw).min(bm.w - 1)) as usize]);
                            }
                        }
                        v
                    };
                    let mut l = Line { y, h: dh, image: Some((px, dw, dh, x0)), ..Default::default() };
                    if link.is_some() {
                        l.runs.push(Run { x: x0, w: dw, text: String::new(), bold: false, mono: false, size: 16, link, dim: false, color: None, bg: None });
                    }
                    lines.push(l);
                    y += dh + 10;
                } else if !alt.is_empty() || matches!(imgs.get(id as usize), Some(Img::Queued) | Some(Img::Loading(_))) {
                    let label = if alt.is_empty() { "[image]".to_string() } else { format!("[{}]", alt) };
                    let w = gfx::text_width_sz(&label, 14, false);
                    let mut l = Line { y, h: 22, ..Default::default() };
                    l.runs.push(Run { x: x0, w, text: label, bold: false, mono: false, size: 14, link, dim: true, color: None, bg: None });
                    lines.push(l);
                    y += 26;
                }
                continue;
            }
            if let Kind::Grid(gid) = b.kind {
                if let Some(g) = doc.grids.get(gid as usize) {
                    let x0 = left + b.indent as i32 * 22 + b.ml as i32;
                    y = Self::grid(doc, g, x0, xmax_all, y, lines, imgs, depth);
                }
                continue;
            }
            if b.kind == Kind::Rule {
                lines.push(Line { y: y + 8, h: 1, rule: Some((left, xmax_all)), ..Default::default() });
                y += 18;
                continue;
            }
            if b.kind == Kind::Pre {
                let cols = ((xmax_all - left - 28) / font::CW).max(8) as usize;
                y += 6;
                lines.push(Line { y, h: 8, pre_bg: Some((left, xmax_all)), ..Default::default() });
                y += 8;
                let mut text = String::new();
                for s in &b.spans {
                    text.push_str(&s.text);
                }
                for raw in text.split('\n') {
                    let raw = raw.replace('\t', "    ");
                    let chars: Vec<char> = raw.chars().collect();
                    let mut chunks: Vec<String> = chars.chunks(cols).map(|c| c.iter().collect()).collect();
                    if chunks.is_empty() {
                        chunks.push(String::new());
                    }
                    for ch in chunks {
                        let w = font::CW * ch.len() as i32;
                        let mut l = Line { y, h: font::CH, pre_bg: Some((left, xmax_all)), ..Default::default() };
                        l.runs.push(Run { x: left + 14, w, text: ch, bold: false, mono: true, size: font::MONO, link: None, dim: false, color: None, bg: None });
                        lines.push(l);
                        y += font::CH;
                    }
                }
                lines.push(Line { y, h: 8, pre_bg: Some((left, xmax_all)), ..Default::default() });
                y += 8 + 10;
                continue;
            }
            let base = b.spans.iter().find(|s| !s.text.trim().is_empty()).and_then(|s| s.size).unwrap_or(16);
            let (size, top, bot): (u16, i32, i32) = match b.kind {
                Kind::Heading(n) => ([30, 25, 21, 18, 16, 16][(n as usize).clamp(1, 6) - 1], if bi > 0 && !compact { 16 } else { 0 }, if compact { 4 } else { 8 }),
                Kind::Item => (base, 0, if compact { 2 } else { 4 }),
                _ => (base, 0, if compact { 3 } else { 10 }),
            };
            let top = b.mt.map(|m| m as i32).unwrap_or(top);
            let bot = b.mb.map(|m| m as i32).unwrap_or(bot);
            let block_top = y;
            let bg_idx = match b.bg.filter(|c| Some(*c) != doc.bg) {
                Some(c) => {
                    lines.push(Line { y, h: 0, bgbox: Some((left, xmax_all, c)), ..Default::default() });
                    Some(lines.len() - 1)
                }
                None => None,
            };
            y += top;
            let x0 = left + b.indent as i32 * 22 + b.ml as i32 + match b.kind { Kind::Item => 20, Kind::Quote => 16, _ => 0 };
            let quote = b.kind == Kind::Quote;
            let lh = size as i32 * 14 / 10;
            let mut x = x0;
            let mut cur = Line { y, h: lh, ..Default::default() };
            if b.kind == Kind::Item {
                cur.bullet = Some((x0 - 16, b.bullet.clone()));
            }
            if quote {
                cur.bar = Some(x0 - 10);
            }
            let mut pending = false;
            let first_line = y;
            let _ = first_line;
            macro_rules! newline {
                () => {{
                    let mut done = core::mem::replace(&mut cur, Line { y: 0, h: lh, ..Default::default() });
                    align_line(&mut done, x0, xmax_all, b.align, b.kind);
                    y += done.h;
                    lines.push(done);
                    cur.y = y;
                    if quote {
                        cur.bar = Some(x0 - 10);
                    }
                    x = x0;
                }};
            }
            for sp in &b.spans {
                let bold = sp.bold || matches!(b.kind, Kind::Heading(_));
                let msize = if sp.mono { font::MONO } else if matches!(b.kind, Kind::Heading(_)) { size } else { sp.size.unwrap_or(size) };
                for (si, seg) in sp.text.split('\n').enumerate() {
                    if si > 0 {
                        newline!();
                        pending = false;
                    }
                    for (wi, word) in seg.split(' ').enumerate() {
                        if wi > 0 {
                            pending = true;
                        }
                        if word.is_empty() {
                            continue;
                        }
                        let ww = if sp.mono { font::CW * word.len() as i32 } else { gfx::text_width_sz(word, msize, bold) };
                        let sw = if sp.mono { font::CW } else { gfx::text_width_sz(" ", msize, bold) };
                        let mut gap = if pending && x > x0 { sw } else { 0 };
                        if x + gap + ww > xmax_all && x > x0 {
                            newline!();
                            gap = 0;
                        }
                        cur.runs.push(Run { x: x + gap, w: ww, text: word.to_string(), bold, mono: sp.mono, size: msize, link: sp.link, dim: quote, color: sp.color, bg: b.bg });
                        cur.h = cur.h.max(if sp.mono { font::CH } else { msize as i32 * 14 / 10 });
                        x += gap + ww;
                        pending = false;
                    }
                }
            }
            align_line(&mut cur, x0, xmax_all, b.align, b.kind);
            y += cur.h;
            lines.push(cur);
            y += bot;
            if let Some(i) = bg_idx {
                lines[i].h = y - block_top;
            }
        }
        y
    }

    fn field_wh(f: &html::Field, room: i32) -> Option<(i32, i32)> {
        Some(match f.kind {
            FieldKind::Text | FieldKind::Password => (((if f.size > 0 { f.size as i32 } else { 22 }) * 9 + 24).clamp(120, room), 30),
            FieldKind::TextArea => ((if f.size > 0 { f.size as i32 * 9 + 24 } else { 480 }).clamp(160, room), (if f.rows > 0 { f.rows as i32 } else { 4 }).clamp(2, 12) * 20 + 14),
            FieldKind::Select => {
                let mw = f.options.iter().map(|o| gfx::text_width_sz(&o.1, 14, false)).max().unwrap_or(60);
                ((mw + 48).clamp(120, room), 30)
            }
            FieldKind::Checkbox | FieldKind::Radio => (20, 20),
            FieldKind::Submit => ((gfx::text_width_sz(&f.placeholder, 14, true) + 32).clamp(70, room), 30),
            FieldKind::Hidden => return None,
        })
    }

    fn measure(doc: &Doc, blocks: &[Block], imgs: &[Img], depth: u8) -> (i32, i32) {
        let (mut mx, mut mn) = (0, 0);
        for b in blocks {
            let pad = b.indent as i32 * 22 + b.ml as i32 + match b.kind { Kind::Item => 20, Kind::Quote => 16, _ => 0 };
            let (a, c) = match b.kind {
                Kind::Field(id) => match doc.fields.get(id as usize).and_then(|f| Self::field_wh(f, 600)) {
                    Some((w, _)) => (w, w),
                    None => (0, 0),
                },
                Kind::Image(id) => match (imgs.get(id as usize), doc.images.get(id as usize)) {
                    (Some(Img::Ready(bm)), Some(r)) => {
                        let w = if r.w > 0 { r.w as i32 } else { bm.w };
                        (w, 40.min(w))
                    }
                    (_, Some(r)) if r.w > 0 => (r.w as i32, 40.min(r.w as i32)),
                    _ => {
                        let t = b.spans.first().map(|s| s.text.as_str()).unwrap_or("");
                        let w = if t.is_empty() { 0 } else { gfx::text_width_sz(t, 14, false) + 12 };
                        (w, w.min(60))
                    }
                },
                Kind::Rule => (0, 0),
                Kind::Grid(gid) => match doc.grids.get(gid as usize) {
                    Some(g) if depth < 5 => Self::measure_grid(doc, g, imgs, depth + 1),
                    _ => (0, 0),
                },
                Kind::Pre => {
                    let mut text = String::new();
                    for sp in &b.spans {
                        text.push_str(&sp.text);
                    }
                    let longest = text.split('\n').map(|l| l.chars().count()).max().unwrap_or(0) as i32;
                    (longest * font::CW + 28, (longest.min(12)) * font::CW)
                }
                _ => {
                    let size = match b.kind {
                        Kind::Heading(n) => [30, 25, 21, 18, 16, 16][(n as usize).clamp(1, 6) - 1],
                        _ => b.spans.iter().find(|s| !s.text.trim().is_empty()).and_then(|s| s.size).unwrap_or(16),
                    };
                    let (mut line_w, mut best, mut word_best) = (0, 0, 0);
                    for sp in &b.spans {
                        let bold = sp.bold || matches!(b.kind, Kind::Heading(_));
                        let msize = if sp.mono { font::MONO } else { sp.size.unwrap_or(size) };
                        let tw = |t: &str| if sp.mono { font::CW * t.len() as i32 } else { gfx::text_width_sz(t, msize, bold) };
                        for (si, seg) in sp.text.split('\n').enumerate() {
                            if si > 0 {
                                best = best.max(line_w);
                                line_w = 0;
                            }
                            for word in seg.split(' ').filter(|w| !w.is_empty()) {
                                let w = tw(word);
                                word_best = word_best.max(w);
                                line_w += w + tw(" ");
                            }
                        }
                    }
                    best = best.max(line_w);
                    (best, word_best)
                }
            };
            mx = mx.max(a + pad);
            mn = mn.max(c + pad);
        }
        (mx, mn)
    }

    fn table_cols(doc: &Doc, g: &html::Grid, imgs: &[Img], depth: u8) -> (Vec<i32>, Vec<i32>) {
        let n = g.rows.iter().map(|r| r.iter().map(|c| c.span as usize).sum::<usize>()).max().unwrap_or(0).min(40);
        let mut nat = alloc::vec![0i32; n];
        let mut min = alloc::vec![0i32; n];
        let pad = 2 * CELL_PAD + 1;
        for pass in 0..2 {
            for row in &g.rows {
                let mut col = 0;
                for c in row {
                    let span = (c.span as usize).max(1);
                    if col + span > n {
                        break;
                    }
                    let (mut a, mut m) = Self::measure(doc, &c.blocks, imgs, depth);
                    a += pad;
                    m += pad;
                    if let Some((w, false)) = c.width {
                        a = a.max(w as i32 + pad);
                        m = m.max(w as i32 + pad).min(a);
                    }
                    m = m.min(a);
                    if span == 1 && pass == 0 {
                        nat[col] = nat[col].max(a);
                        min[col] = min[col].max(m);
                    } else if span > 1 && pass == 1 {
                        let have: i32 = nat[col..col + span].iter().sum();
                        if a > have {
                            let add = (a - have) / span as i32 + 1;
                            for k in col..col + span {
                                nat[k] += add;
                            }
                        }
                        let have: i32 = min[col..col + span].iter().sum();
                        if m > have {
                            let add = (m - have) / span as i32 + 1;
                            for k in col..col + span {
                                min[k] += add;
                            }
                        }
                    }
                    col += span;
                }
            }
        }
        (nat, min)
    }

    fn measure_grid(doc: &Doc, g: &html::Grid, imgs: &[Img], depth: u8) -> (i32, i32) {
        match g.kind {
            GridKind::Table => {
                let (nat, min) = Self::table_cols(doc, g, imgs, depth);
                (nat.iter().sum(), min.iter().sum())
            }
            _ => {
                let items: Vec<&html::Cell> = g.rows.iter().flatten().collect();
                let gap = g.gap as i32;
                let cols = if g.kind == GridKind::Cols { g.tracks.len().max(1) } else { items.len().max(1) };
                let mut best = (0, 0);
                for chunk in items.chunks(cols) {
                    let (mut a, mut m) = (0, 0);
                    for c in chunk {
                        let (ca, cm) = Self::measure(doc, &c.blocks, imgs, depth);
                        a += ca + gap;
                        m = m.max(cm);
                    }
                    best.0 = i32::max(best.0, a - gap);
                    best.1 = i32::max(best.1, if g.wrap { m } else { chunk.iter().map(|c| Self::measure(doc, &c.blocks, imgs, depth).1).sum::<i32>() });
                }
                best
            }
        }
    }

    fn fit(nat: &[i32], min: &[i32], target: i32) -> Vec<i32> {
        let total: i32 = nat.iter().sum();
        let summin: i32 = min.iter().sum();
        if total == 0 {
            return nat.to_vec();
        }
        if total <= target {
            let extra = target - total;
            return nat.iter().map(|&w| w + (extra as i64 * w as i64 / total as i64) as i32).collect();
        }
        if summin >= target {
            return nat.iter().zip(min).map(|(_, &m)| (m as i64 * target as i64 / summin.max(1) as i64) as i32).collect();
        }
        let span = (total - summin).max(1) as i64;
        nat.iter().zip(min).map(|(&a, &m)| m + ((a - m) as i64 * (target - summin) as i64 / span) as i32).collect()
    }

    fn cell_box(lines: &mut Vec<Line>, x: i32, w: i32, y: i32, bg: Option<u32>, frame: bool, doc_bg: Option<u32>) -> (Option<usize>, Option<usize>) {
        let b = match bg.filter(|c| Some(*c) != doc_bg) {
            Some(c) => {
                lines.push(Line { y, h: 0, bgbox: Some((x, x + w, c)), ..Default::default() });
                Some(lines.len() - 1)
            }
            None => None,
        };
        let f = if frame {
            lines.push(Line { y, h: 0, frame: Some((x, x + w)), ..Default::default() });
            Some(lines.len() - 1)
        } else {
            None
        };
        (b, f)
    }

    fn grid(doc: &Doc, g: &html::Grid, x0: i32, xmax: i32, y0: i32, lines: &mut Vec<Line>, imgs: &[Img], depth: u8) -> i32 {
        if depth >= 5 {
            return y0;
        }
        let room = (xmax - x0).max(40);
        let explicit = match g.width {
            Some((p, true)) => Some((room * p as i32 / 100).max(40)),
            Some((w, false)) => Some((w as i32).clamp(40, room)),
            None => None,
        };
        let mut y = y0;
        let gap = g.gap as i32;
        let after = if depth > 0 { 3 } else { 10 };
        if g.kind == GridKind::Table {
            let (nat, min) = Self::table_cols(doc, g, imgs, depth + 1);
            if nat.is_empty() {
                return y;
            }
            let total: i32 = nat.iter().sum();
            let target = match explicit {
                Some(w) => w,
                None => total.min(room),
            };
            let widths = Self::fit(&nat, &min, target);
            let tw: i32 = widths.iter().sum();
            let tx = if g.center { x0 + (room - tw).max(0) / 2 } else { x0 };
            for row in &g.rows {
                let mut col = 0;
                let mut x = tx;
                let mut boxes: Vec<(Option<usize>, Option<usize>)> = Vec::new();
                let mut row_end = y;
                for c in row {
                    let span = (c.span as usize).max(1);
                    if col + span > widths.len() {
                        break;
                    }
                    let w: i32 = widths[col..col + span].iter().sum();
                    boxes.push(Self::cell_box(lines, x, w, y, c.bg, g.border, doc.bg));
                    let ye = Self::flow(doc, &c.blocks, x + CELL_PAD, x + w - CELL_PAD, y + CELL_PAD / 2, lines, imgs, depth + 1);
                    row_end = row_end.max(ye + CELL_PAD / 2);
                    x += w;
                    col += span;
                }
                let rh = (row_end - y).max(20);
                for (b, f) in boxes {
                    if let Some(i) = b {
                        lines[i].h = rh;
                    }
                    if let Some(i) = f {
                        lines[i].h = rh;
                    }
                }
                y += rh;
            }
            return y + after;
        }
        let items: Vec<&html::Cell> = g.rows.iter().flatten().collect();
        if items.is_empty() {
            return y;
        }
        let avail = explicit.unwrap_or(room);
        let ax = if g.center { x0 + (room - avail).max(0) / 2 } else { x0 };
        let mut rows: Vec<Vec<(usize, i32)>> = Vec::new();
        let mut col_widths: Option<Vec<i32>> = None;
        if g.kind == GridKind::Cols {
            let mut tracks = g.tracks.clone();
            if g.auto_min > 0 {
                let n = ((avail + gap) / (g.auto_min as i32 + gap)).clamp(1, 12) as usize;
                tracks = alloc::vec![crate::css::Track::Fr(4); n];
            }
            let n = tracks.len().max(1);
            let fixed: i32 = tracks.iter().map(|t| if let crate::css::Track::Px(p) = t { *p as i32 } else { 0 }).sum();
            let frs: i32 = tracks.iter().map(|t| if let crate::css::Track::Fr(f) = t { *f as i32 } else { 0 }).sum();
            let left_over = (avail - fixed - gap * (n as i32 - 1)).max(n as i32 * 20);
            let widths: Vec<i32> = tracks.iter().map(|t| match t {
                crate::css::Track::Px(p) => (*p as i32).min(avail),
                crate::css::Track::Fr(f) => left_over * *f as i32 / frs.max(1),
            }).collect();
            for chunk in (0..items.len()).collect::<Vec<_>>().chunks(n) {
                rows.push(chunk.iter().enumerate().map(|(k, &i)| (i, widths[k])).collect());
            }
            col_widths = Some(widths);
        } else {
            let nats: Vec<(i32, i32)> = items.iter().map(|c| {
                let (a, m) = Self::measure(doc, &c.blocks, imgs, depth + 1);
                match c.width {
                    Some((w, false)) => (w as i32, (w as i32).min(m.max(20))),
                    Some((p, true)) => (avail * p as i32 / 100, 20),
                    None => (a.clamp(20, avail), m.clamp(10, avail)),
                }
            }).collect();
            let mut line: Vec<usize> = Vec::new();
            let mut used = 0;
            let mut groups: Vec<Vec<usize>> = Vec::new();
            for (i, n) in nats.iter().enumerate() {
                if g.wrap && !line.is_empty() && used + gap + n.0 > avail {
                    groups.push(core::mem::take(&mut line));
                    used = 0;
                }
                used += n.0 + if line.is_empty() { 0 } else { gap };
                line.push(i);
            }
            if !line.is_empty() {
                groups.push(line);
            }
            for grp in groups {
                let nat: Vec<i32> = grp.iter().map(|&i| nats[i].0).collect();
                let min: Vec<i32> = grp.iter().map(|&i| nats[i].1).collect();
                let gaps = gap * (grp.len() as i32 - 1);
                let total: i32 = nat.iter().sum::<i32>() + gaps;
                let mut widths = nat.clone();
                if total > avail {
                    widths = Self::fit(&nat, &min, (avail - gaps).max(grp.len() as i32 * 10));
                } else {
                    let extra = avail - total;
                    let grow: i32 = grp.iter().map(|&i| items[i].grow as i32).sum();
                    if grow > 0 {
                        for (k, &i) in grp.iter().enumerate() {
                            widths[k] += extra * items[i].grow as i32 / grow;
                        }
                    }
                }
                rows.push(grp.iter().enumerate().map(|(k, &i)| (i, widths[k])).collect());
            }
        }
        let _ = col_widths.take();
        for row in rows {
            let used: i32 = row.iter().map(|r| r.1).sum::<i32>() + gap * (row.len() as i32 - 1);
            let free = (avail - used).max(0);
            let grow_any = g.kind == GridKind::Flex && row.iter().any(|r| items[r.0].grow > 0);
            let (mut x, mut step) = (ax, gap);
            if g.kind == GridKind::Flex && !grow_any {
                match g.justify {
                    1 => x += free / 2,
                    2 => x += free,
                    3 if row.len() > 1 => step = gap + free / (row.len() as i32 - 1),
                    4 => {
                        let s = free / row.len() as i32;
                        x += s / 2;
                        step = gap + s;
                    }
                    _ => {}
                }
            }
            let mut boxes = Vec::new();
            let mut row_end = y;
            for (i, w) in row {
                let c = items[i];
                boxes.push(Self::cell_box(lines, x, w, y, c.bg, false, doc.bg));
                let ye = Self::flow(doc, &c.blocks, x, x + w, y, lines, imgs, depth + 1);
                row_end = row_end.max(ye);
                x += w + step;
            }
            let rh = row_end - y;
            for (b, _) in boxes {
                if let Some(i) = b {
                    lines[i].h = rh;
                }
            }
            y += rh + gap;
        }
        y + after
    }

    fn max_scroll(&self) -> i32 {
        self.layout.as_ref().map(|l| (l.height - self.view_h).max(0)).unwrap_or(0)
    }
    fn clamp_scroll(&mut self) {
        self.scroll = self.scroll.clamp(0, self.max_scroll());
    }

    fn link_at(&self, x: i32, y: i32) -> Option<u16> {
        let l = self.layout.as_ref()?;
        let py = y - TOOL_H + self.scroll;
        for line in &l.lines {
            if py >= line.y && py < line.y + line.h {
                for r in &line.runs {
                    if r.link.is_some() && x >= r.x && x < r.x + r.w {
                        return r.link;
                    }
                }
            }
        }
        None
    }

    fn field_at(&self, x: i32, y: i32) -> Option<u16> {
        let l = self.layout.as_ref()?;
        let py = y - TOOL_H + self.scroll;
        for line in &l.lines {
            if py >= line.y && py < line.y + line.h {
                for fb in &line.fields {
                    let fy = line.y + (line.h - fb.h) / 2;
                    if x >= fb.x && x < fb.x + fb.w && py >= fy && py < fy + fb.h {
                        return Some(fb.id);
                    }
                }
            }
        }
        None
    }

    fn cycle_select(&mut self, fid: u16, dir: i32) {
        let doc = self.entries[self.idx].doc.clone();
        let opts = &doc.fields[fid as usize].options;
        if opts.is_empty() {
            return;
        }
        let v = &mut self.entries[self.idx].vals[fid as usize];
        let cur = opts.iter().position(|o| o.0 == v.text).unwrap_or(0) as i32;
        let next = (cur + dir).rem_euclid(opts.len() as i32) as usize;
        v.text = opts[next].0.clone();
    }

    fn pick_radio(&mut self, fid: u16) {
        let doc = self.entries[self.idx].doc.clone();
        let f = &doc.fields[fid as usize];
        let vals = &mut self.entries[self.idx].vals;
        for (i, o) in doc.fields.iter().enumerate() {
            if o.kind == FieldKind::Radio && o.form == f.form && o.name == f.name {
                vals[i].checked = i == fid as usize;
            }
        }
    }

    fn click_field(&mut self, fid: u16) {
        let doc = self.entries[self.idx].doc.clone();
        let f = &doc.fields[fid as usize];
        self.focus = Some(fid);
        match f.kind {
            FieldKind::Checkbox => {
                let v = &mut self.entries[self.idx].vals[fid as usize];
                v.checked = !v.checked;
            }
            FieldKind::Radio => self.pick_radio(fid),
            FieldKind::Select => self.cycle_select(fid, 1),
            FieldKind::Submit => self.submit(f.form, Some(fid)),
            _ => {}
        }
    }

    fn reveal(&mut self, fid: u16) {
        let Some(l) = self.layout.as_ref() else { return };
        for line in &l.lines {
            if line.fields.iter().any(|f| f.id == fid) {
                if line.y - self.scroll < 0 || line.y + line.h - self.scroll > self.view_h {
                    self.scroll = line.y - self.view_h / 3;
                }
                break;
            }
        }
        self.clamp_scroll();
    }

    fn field_key(&mut self, e: KeyEvent, fid: u16) -> bool {
        let doc = self.entries[self.idx].doc.clone();
        let f = &doc.fields[fid as usize];
        let kind = f.kind;
        match e.key {
            Key::Esc => {
                self.focus = None;
                return true;
            }
            Key::Tab => {
                let n = doc.fields.len() as i32;
                let step = if e.shift { -1 } else { 1 };
                let mut i = fid as i32;
                for _ in 0..n {
                    i = (i + step).rem_euclid(n);
                    if doc.fields[i as usize].kind != FieldKind::Hidden {
                        break;
                    }
                }
                self.focus = Some(i as u16);
                self.reveal(i as u16);
                return true;
            }
            _ => {}
        }
        let text_like = matches!(kind, FieldKind::Text | FieldKind::Password | FieldKind::TextArea);
        let v = &mut self.entries[self.idx].vals[fid as usize];
        match e.key {
            Key::Char(c) if text_like && !e.ctrl && !e.alt && (c.is_ascii_graphic() || c == ' ') => {
                if v.text.len() < 8192 {
                    v.text.push(c);
                }
            }
            Key::Backspace if text_like => {
                v.text.pop();
            }
            Key::Enter if kind == FieldKind::TextArea => v.text.push('\n'),
            Key::Enter if matches!(kind, FieldKind::Text | FieldKind::Password) => {
                let first = doc.fields.iter().position(|o| o.form == f.form && o.kind == FieldKind::Submit).map(|i| i as u16);
                self.submit(f.form, first);
            }
            Key::Up | Key::Left if kind == FieldKind::Select => self.cycle_select(fid, -1),
            Key::Down | Key::Right | Key::Enter | Key::Char(' ') if kind == FieldKind::Select => self.cycle_select(fid, 1),
            Key::Char(' ') | Key::Enter if kind == FieldKind::Checkbox => v.checked = !v.checked,
            Key::Char(' ') | Key::Enter if kind == FieldKind::Radio => self.pick_radio(fid),
            Key::Char(' ') | Key::Enter if kind == FieldKind::Submit => self.submit(f.form, Some(fid)),
            _ => return false,
        }
        self.reveal(fid);
        true
    }

    fn submit(&mut self, form: u16, submitter: Option<u16>) {
        if form == NO_FORM {
            self.status = "This control is not inside a form".to_string();
            return;
        }
        let doc = self.entries[self.idx].doc.clone();
        let Some(fm) = doc.forms.get(form as usize) else { return };
        let vals = self.entries[self.idx].vals.clone();
        let mut pairs: Vec<(String, String)> = Vec::new();
        for (i, f) in doc.fields.iter().enumerate() {
            if f.form != form || f.name.is_empty() {
                continue;
            }
            let v = &vals[i];
            match f.kind {
                FieldKind::Checkbox | FieldKind::Radio => {
                    if v.checked {
                        pairs.push((f.name.clone(), f.value.clone()));
                    }
                }
                FieldKind::Submit => {
                    if submitter == Some(i as u16) {
                        pairs.push((f.name.clone(), if f.value.is_empty() { f.placeholder.clone() } else { f.value.clone() }));
                    }
                }
                FieldKind::TextArea => pairs.push((f.name.clone(), v.text.replace('\n', "\r\n"))),
                _ => pairs.push((f.name.clone(), v.text.clone())),
            }
        }
        let body = pairs.iter().map(|(k, v)| format!("{}={}", encode(k), encode(v))).collect::<Vec<_>>().join("&");
        let insecure = self.entries[self.idx].url.starts_with("https://") && !self.entries[self.idx].verified;
        if fm.post {
            self.start_req(fm.action.clone(), None, false, insecure, Some(body.into_bytes()));
        } else {
            let base = fm.action.split(['#', '?']).next().unwrap_or("");
            let url = if body.is_empty() { base.to_string() } else { format!("{}?{}", base, body) };
            self.start_req(url, None, false, insecure, None);
        }
    }

    fn addr_rect(w: i32) -> (i32, i32, i32, i32) {
        (122, 9, w - 134, 30)
    }
}

struct Theme {
    bg: u32,
    border: u32,
    text: u32,
    faint: u32,
}

fn draw_field(page: &Canvas, x: i32, y: i32, fb: &FieldBox, f: &html::Field, v: &FieldVal, focused: bool, hover: bool, th: &Theme, caret: bool) {
    let (w, h) = (fb.w, fb.h);
    let ring = if focused { col::accent() } else { th.border };
    match f.kind {
        FieldKind::Text | FieldKind::Password | FieldKind::Select => {
            page.fill_round(x, y, w, h, 6, th.bg, 255);
            page.ring_round(x, y, w, h, 6, ring, if focused { 255 } else { 210 });
            let (mut t, shade) = if f.kind == FieldKind::Select {
                (f.options.iter().find(|o| o.0 == v.text).map(|o| o.1.clone()).unwrap_or_default(), th.text)
            } else if v.text.is_empty() && !focused {
                (f.placeholder.clone(), th.faint)
            } else if f.kind == FieldKind::Password {
                ("*".repeat(v.text.len()), th.text)
            } else {
                (v.text.clone(), th.text)
            };
            let avail = w - if f.kind == FieldKind::Select { 40 } else { 22 };
            while gfx::text_width_sz(&t, 14, false) > avail && t.len() > 1 {
                if f.kind == FieldKind::Select {
                    t.pop();
                } else {
                    t.remove(0);
                }
            }
            let cl = page.clipped(x + 4, y, w - 8, h);
            cl.text_sz(x + 10, y + (h - 20) / 2, &t, shade, 14, false);
            if f.kind == FieldKind::Select {
                page.triangle((x + w - 24, y + h / 2 - 3), (x + w - 12, y + h / 2 - 3), (x + w - 18, y + h / 2 + 4), th.text);
            } else if focused && caret {
                let tw = if v.text.is_empty() && !focused { 0 } else { gfx::text_width_sz(&t, 14, false) };
                page.fill_rect(x + 10 + tw, y + 7, 2, h - 14, th.text);
            }
        }
        FieldKind::TextArea => {
            page.fill_round(x, y, w, h, 6, th.bg, 255);
            page.ring_round(x, y, w, h, 6, ring, if focused { 255 } else { 210 });
            let rows = ((h - 14) / 20).max(1) as usize;
            let (src, shade) = if v.text.is_empty() && !focused { (f.placeholder.clone(), th.faint) } else { (v.text.clone(), th.text) };
            let all: Vec<&str> = src.split('\n').collect();
            let first = all.len().saturating_sub(rows);
            let cl = page.clipped(x + 4, y + 2, w - 8, h - 4);
            let mut last_w = 0;
            for (i, line) in all[first..].iter().enumerate() {
                let mut t = line.to_string();
                while gfx::text_width_sz(&t, 14, false) > w - 24 && t.len() > 1 {
                    t.remove(0);
                }
                last_w = gfx::text_width_sz(&t, 14, false);
                cl.text_sz(x + 10, y + 7 + i as i32 * 20, &t, shade, 14, false);
            }
            if focused && caret {
                let row = (all.len() - first).saturating_sub(1) as i32;
                let cx = if v.text.is_empty() { 0 } else { last_w };
                page.fill_rect(x + 10 + cx, y + 8 + row * 20, 2, 16, th.text);
            }
        }
        FieldKind::Checkbox => {
            page.fill_round(x, y, w, h, 4, th.bg, 255);
            page.ring_round(x, y, w, h, 4, ring, 230);
            if v.checked {
                page.thick_line(x + 4, y + 10, x + 8, y + 14, 2, col::accent());
                page.thick_line(x + 8, y + 14, x + 15, y + 5, 2, col::accent());
            }
        }
        FieldKind::Radio => {
            page.fill_round(x, y, w, h, 10, th.bg, 255);
            page.ring_round(x, y, w, h, 10, ring, 230);
            if v.checked {
                page.fill_round(x + 5, y + 5, 10, 10, 5, col::accent(), 255);
            }
        }
        FieldKind::Submit => wm::widgets::button(page, x, y, w, h, &f.placeholder, hover, true),
        FieldKind::Hidden => {}
    }
}

impl App for Browser {
    fn title(&self) -> String {
        let t = self.entries.get(self.idx).map(|e| e.doc.title.clone()).unwrap_or_default();
        let t = if t.is_empty() { self.entries.get(self.idx).map(|e| e.url.clone()).unwrap_or_default() } else { t };
        if self.loading.is_some() { format!("Loading... - Browser") } else { format!("{} - Browser", t) }
    }
    fn min_size(&self) -> (i32, i32) {
        (480, 320)
    }

    fn tick(&mut self, now: u64) -> bool {
        self.now = now;
        let mut changed = false;
        if let Some(l) = &self.loading {
            let (msg, done) = {
                let p = l.prog.borrow();
                let m = if p.got > 0 { format!("{} - {} KB", p.msg, p.got / 1024) } else { p.msg.clone() };
                let m = if l.earlier.is_some() { format!("https failed, trying http: {}", m) } else { m };
                (m, p.result.is_some())
            };
            self.status = msg;
            changed = true;
            if done {
                let mut l = self.loading.take().unwrap();
                let res = l.prog.borrow_mut().result.take().unwrap();
                if let (Err(e), Some(fb)) = (&res, l.fallback.take()) {
                    if errpage::offers_http_fallback(e) {
                        let first = e.clone();
                        self.start(fb, None, l.replace, false);
                        if let Some(n) = self.loading.as_mut() {
                            n.earlier = Some(first);
                        }
                        return true;
                    }
                }
                let url = match &res {
                    Ok(r) => r.url.clone(),
                    Err(_) => l.url.clone(),
                };
                let (replace, earlier) = (l.replace, l.earlier.take());
                self.input = url.clone();
                self.cursor = self.input.len();
                self.pending_post = if res.is_ok() { l.post.take() } else { None };
                self.finish(url, res, replace, earlier);
            }
        }
        if let Some(st) = self.styles.as_mut() {
            for i in 0..st.progs.len() {
                if st.texts[i].is_none() {
                    let r = st.progs[i].borrow_mut().result.take();
                    if let Some(res) = r {
                        st.texts[i] = Some(match res {
                            Ok(r) if r.status < 400 => String::from_utf8_lossy(&r.body).to_string(),
                            _ => String::new(),
                        });
                    }
                }
            }
            let got = st.texts.iter().filter(|t| t.is_some()).count();
            self.status = format!("Loading styles ({}/{})", got, st.texts.len());
            changed = true;
            if got == st.texts.len() || self.now.saturating_sub(st.started) > 10_000 {
                let sheets: Vec<(String, String)> = st.texts.iter().enumerate().map(|(i, t)| (st.media.get(i).cloned().unwrap_or_default(), t.clone().unwrap_or_default())).collect();
                let (url, text, note, replace, verified, tls) = (st.url.clone(), st.text.clone(), st.note.clone(), st.replace, st.verified, st.tls);
                self.pending_post = st.post.clone();
                self.styles = None;
                let d = Self::html_doc(html::parse_with(&text, &url, &sheets, self.media_env()), note.clone());
                let src = if d.media_breaks.is_empty() { None } else { Some(Rc::new(Source { text, url: url.clone(), sheets, note })) };
                self.place(url, Rc::new(d), false, replace);
                self.entries[self.idx].src = src;
                self.entries[self.idx].verified = verified;
                self.entries[self.idx].tls = tls;
                self.status.clear();
            }
        }
        let page_busy = self.loading.is_some() || self.styles.is_some();
        let mut relayout = false;
        if let Some(e) = self.entries.get_mut(self.idx) {
            let doc = e.doc.clone();
            let mut active = e.imgs.iter().filter(|i| matches!(i, Img::Loading(_))).count();
            for (i, st) in e.imgs.iter_mut().enumerate() {
                match st {
                    Img::Queued if !page_busy && active < 4 => {
                        *st = Img::Loading(http::fetch(&doc.images[i].url));
                        active += 1;
                    }
                    Img::Loading(p) => {
                        let done = p.borrow().result.is_some();
                        if done {
                            let res = p.borrow_mut().result.take().unwrap();
                            *st = match res {
                                Ok(r) if r.status < 400 => imgdec::decode(&r.body, col::win()).map(Img::Ready).unwrap_or(Img::Failed),
                                _ => Img::Failed,
                            };
                            relayout = true;
                        }
                    }
                    _ => {}
                }
            }
            if active > 0 && !page_busy {
                let total = e.imgs.len();
                let left = e.imgs.iter().filter(|i| matches!(i, Img::Queued | Img::Loading(_))).count();
                self.status = format!("Loading images ({}/{})", total - left, total);
                changed = true;
            } else if self.status.starts_with("Loading images") {
                self.status.clear();
                changed = true;
            }
        }
        if relayout {
            self.layout = None;
            changed = true;
        }
        changed
    }

    fn mouse(&mut self, e: MouseEv) {
        self.mx = e.x;
        self.my = e.y;
        self.hover = if e.y >= TOOL_H { self.link_at(e.x, e.y) } else { None };
        match e.kind {
            MouseKind::Wheel(d) => {
                self.scroll -= d * 64;
                self.clamp_scroll();
            }
            MouseKind::Down(1) => {
                let w = self.layout.as_ref().map(|l| l.width).unwrap_or(600);
                if e.y < TOOL_H {
                    let (ax, ay, _aw, ah) = Self::addr_rect(w.max(e.x + 20));
                    if wm::widgets::hit(e.x, e.y, 10, 10, 32, 28) {
                        self.back();
                    } else if wm::widgets::hit(e.x, e.y, 46, 10, 32, 28) {
                        self.forward();
                    } else if wm::widgets::hit(e.x, e.y, 82, 10, 32, 28) {
                        if self.loading.is_some() {
                            self.cancel();
                        } else {
                            self.reload();
                        }
                    } else if e.x >= ax && e.y >= ay && e.y < ay + ah {
                        self.editing = true;
                        self.sel_all = true;
                        self.cursor = self.input.len();
                    } else {
                        self.editing = false;
                    }
                } else {
                    self.editing = false;
                    if let Some(fid) = self.field_at(e.x, e.y) {
                        self.click_field(fid);
                    } else {
                        self.focus = None;
                        if let Some(i) = self.link_at(e.x, e.y) {
                            let u = self.entries[self.idx].doc.links[i as usize].clone();
                            self.go(&u);
                        }
                    }
                }
            }
            _ => {}
        }
    }

    fn key(&mut self, e: KeyEvent) {
        if self.editing {
            match e.key {
                Key::Enter => {
                    let t = self.input.clone();
                    self.go(&t);
                }
                Key::Esc => {
                    self.editing = false;
                    self.input = self.entries.get(self.idx).map(|x| if x.url == "about:home" { String::new() } else { x.url.clone() }).unwrap_or_default();
                }
                Key::Backspace => {
                    if self.sel_all {
                        self.input.clear();
                        self.cursor = 0;
                        self.sel_all = false;
                    } else if self.cursor > 0 {
                        self.cursor -= 1;
                        self.input.remove(self.cursor);
                    }
                }
                Key::Delete => {
                    if self.cursor < self.input.len() {
                        self.input.remove(self.cursor);
                    }
                }
                Key::Left => {
                    self.sel_all = false;
                    self.cursor = self.cursor.saturating_sub(1);
                }
                Key::Right => {
                    self.sel_all = false;
                    self.cursor = (self.cursor + 1).min(self.input.len());
                }
                Key::Home => self.cursor = 0,
                Key::End => self.cursor = self.input.len(),
                Key::Char(c) if !e.ctrl && c.is_ascii() => {
                    if self.sel_all {
                        self.input.clear();
                        self.cursor = 0;
                        self.sel_all = false;
                    }
                    self.input.insert(self.cursor, c);
                    self.cursor += 1;
                }
                Key::Char('a') if e.ctrl => {
                    self.sel_all = true;
                }
                _ => {}
            }
            return;
        }
        if let Some(fid) = self.focus {
            if !e.ctrl && !e.alt {
                let handled = self.field_key(e, fid);
                if handled || matches!(e.key, Key::Char(_)) {
                    return;
                }
            }
        }
        match e.key {
            Key::Char('l') if e.ctrl => {
                self.editing = true;
                self.sel_all = true;
                self.cursor = self.input.len();
            }
            Key::Esc => self.cancel(),
            Key::Tab => {
                let first = self.entries.get(self.idx).and_then(|en| {
                    en.doc.fields.iter().position(|f| matches!(f.kind, FieldKind::Text | FieldKind::Password | FieldKind::TextArea)).or_else(|| en.doc.fields.iter().position(|f| f.kind != FieldKind::Hidden))
                });
                if let Some(i) = first {
                    self.focus = Some(i as u16);
                    self.reveal(i as u16);
                }
            }
            Key::Char('r') if e.ctrl => self.reload(),
            Key::Char('h') if e.ctrl => self.home(),
            Key::Backspace => self.back(),
            Key::Up => self.scroll -= 48,
            Key::Down => self.scroll += 48,
            Key::PageUp => self.scroll -= self.view_h - 60,
            Key::PageDown | Key::Char(' ') => self.scroll += self.view_h - 60,
            Key::Home => self.scroll = 0,
            Key::End => self.scroll = i32::MAX / 2,
            Key::Char(c) if !e.ctrl && c.is_ascii_graphic() => {
                self.editing = true;
                self.input.clear();
                self.input.push(c);
                self.cursor = 1;
                self.sel_all = false;
            }
            _ => {}
        }
        self.clamp_scroll();
    }

    fn draw(&mut self, c: &Canvas, focused: bool) {
        self.view_h = c.h - TOOL_H - STATUS_H;
        self.reparse_if_needed(c.w);
        c.fill(col::win());
        if self.layout.as_ref().map(|l| l.width != c.w).unwrap_or(true) {
            if let Some(e) = self.entries.get(self.idx) {
                let d = e.doc.clone();
                let l = Self::do_layout(&d, c.w, &self.entries[self.idx].imgs);
                self.layout = Some(l);
                self.clamp_scroll();
            }
        }
        let page = c.clipped(0, TOOL_H, c.w, self.view_h);
        if let Some(l) = &self.layout {
            let hover = self.hover;
            let backdrop = l.page_bg.unwrap_or_else(col::win);
            if let Some(pb) = l.page_bg {
                page.fill_rect(0, 0, c.w, self.view_h, pb);
            }
            let light = crate::css::luminance(backdrop) > 140;
            let base_fg = match l.text {
                Some(t) if crate::css::readable(t, backdrop) => t,
                _ if l.page_bg.is_some() => if light { 0x202124 } else { 0xe8eaed },
                _ => col::fg(),
            };
            let base_dim = gfx::blend(backdrop, base_fg, 150);
            let theme = if l.page_bg.is_some() {
                if light {
                    Theme { bg: 0xffffff, border: 0x8a8d93, text: 0x202124, faint: 0x80868b }
                } else {
                    Theme { bg: 0x2b2d31, border: 0x6b6e76, text: 0xe8eaed, faint: 0x9aa0a6 }
                }
            } else {
                Theme { bg: col::raised(), border: gfx::blend(col::win(), col::fg(), 90), text: col::fg(), faint: col::faint() }
            };
            let caret_on = focused && (self.now / 530) % 2 == 0;
            let hover_field = if self.my >= TOOL_H { self.field_at(self.mx, self.my) } else { None };
            let (doc_fields, vals) = match self.entries.get(self.idx) {
                Some(e) => (e.doc.fields.as_slice(), e.vals.as_slice()),
                None => (&[][..], &[][..]),
            };
            for line in &l.lines {
                let y = line.y - self.scroll;
                if y + line.h < 0 || y > self.view_h {
                    continue;
                }
                let sy = TOOL_H + y;
                if let Some((x0, x1, c)) = line.bgbox {
                    page.fill_rect(x0, sy, x1 - x0, line.h, c);
                }
                if let Some((x0, x1)) = line.frame {
                    page.fill_rect(x0, sy, x1 - x0, 1, theme.border);
                    page.fill_rect(x0, sy + line.h - 1, x1 - x0, 1, theme.border);
                    page.fill_rect(x0, sy, 1, line.h, theme.border);
                    page.fill_rect(x1 - 1, sy, 1, line.h, theme.border);
                }
                if let Some((x0, x1)) = line.pre_bg {
                    page.fill_rect(x0, sy, x1 - x0, line.h, if l.page_bg.is_some() { gfx::blend(backdrop, base_fg, 22) } else { col::raised() });
                }
                if let Some((x0, x1)) = line.rule {
                    page.hspan(x0, sy, x1 - x0, base_fg, 40);
                }
                if let Some(bx) = line.bar {
                    page.fill_rect(bx, sy, 3, line.h, col::accent());
                }
                if let Some((bx, b)) = &line.bullet {
                    page.text_center_y(*bx, sy, line.h, b, base_dim);
                }
                if let Some((px, w, h, x)) = &line.image {
                    page.blit(*x, sy, px, *w, *h);
                }
                for fb in &line.fields {
                    let f = &doc_fields[fb.id as usize];
                    let v = &vals[fb.id as usize];
                    let fy = sy + (line.h - fb.h) / 2;
                    let hov = hover_field == Some(fb.id);
                    draw_field(&page, fb.x, fy, fb, f, v, self.focus == Some(fb.id), hov, &theme, caret_on);
                }
                for (ri, r) in line.runs.iter().enumerate() {
                    if r.text.is_empty() {
                        continue;
                    }
                    let ry = sy + (line.h - if r.mono { font::CH } else { font::line_height(font::Face::Sans, r.size) }) / 2;
                    let back = r.bg.unwrap_or(backdrop);
                    let back_light = crate::css::luminance(back) > 140;
                    let plain = if r.bg.is_some() || l.page_bg.is_some() { if back_light { 0x202124 } else { 0xe8eaed } } else { col::fg() };
                    let authored = r.color.filter(|c| crate::css::readable(*c, back));
                    let color = if r.link.is_some() {
                        let accent = if crate::css::readable(col::accent(), back) { col::accent() } else if back_light { 0x1a0dab } else { 0x8ab4f8 };
                        let c = authored.unwrap_or(accent);
                        if r.link == hover { gfx::blend(c, plain, 90) } else { c }
                    } else if let Some(c) = authored {
                        c
                    } else if r.dim {
                        if r.bg.is_some() || l.page_bg.is_some() { gfx::blend(back, plain, 150) } else { col::dim() }
                    } else {
                        plain
                    };
                    if r.mono {
                        let mono_c = if r.link.is_some() { color } else if let Some(c) = authored { c } else if line.pre_bg.is_some() { plain } else if l.page_bg.is_some() || r.bg.is_some() { plain } else { col::accent() };
                        page.text_mono(r.x, ry, &r.text, mono_c);
                    } else {
                        page.text_sz(r.x, ry, &r.text, color, r.size, r.bold);
                    }
                    if r.link.is_some() {
                        let uw = match line.runs.get(ri + 1) {
                            Some(n) if n.link == r.link => n.x - r.x,
                            _ => r.w,
                        };
                        page.hspan(r.x, sy + line.h - 3, uw, color, if r.link == hover { 255 } else { 90 });
                    }
                }
            }
            wm::widgets::scrollbar(&page, c.w - 9, TOOL_H + 6, self.view_h - 12, l.height, self.view_h, self.scroll);
        }
        c.fill_rect(0, 0, c.w, TOOL_H, col::panel());
        c.hspan(0, TOOL_H - 1, c.w, col::fg(), 24);
        let can = [self.idx > 0, self.idx + 1 < self.entries.len(), true];
        for (i, x) in [10, 46, 82].iter().enumerate() {
            let hov = wm::widgets::hit(self.mx, self.my, *x, 10, 32, 28);
            if hov && can[i] {
                c.fill_round(*x, 10, 32, 28, 7, col::accent(), 40);
            }
            let ic = if can[i] { col::fg() } else { col::faint() };
            let (cx, cy) = (*x + 16, 24);
            match i {
                0 => {
                    c.thick_line(cx + 4, cy - 6, cx - 3, cy, 1, ic);
                    c.thick_line(cx - 3, cy, cx + 4, cy + 6, 1, ic);
                    c.thick_line(cx - 3, cy, cx + 6, cy, 1, ic);
                }
                1 => {
                    c.thick_line(cx - 4, cy - 6, cx + 3, cy, 1, ic);
                    c.thick_line(cx + 3, cy, cx - 4, cy + 6, 1, ic);
                    c.thick_line(cx + 3, cy, cx - 6, cy, 1, ic);
                }
                _ if self.loading.is_some() => {
                    c.thick_line(cx - 5, cy - 5, cx + 5, cy + 5, 1, ic);
                    c.thick_line(cx - 5, cy + 5, cx + 5, cy - 5, 1, ic);
                }
                _ => {
                    c.ring_round(cx - 6, cy - 6, 12, 12, 6, ic, 255);
                    c.triangle((cx + 2, cy - 8), (cx + 8, cy - 6), (cx + 4, cy - 1), ic);
                }
            }
        }
        let (ax, ay, aw, ah) = Self::addr_rect(c.w);
        c.fill_round(ax, ay, aw, ah, 8, col::win(), 255);
        c.ring_round(ax, ay, aw, ah, 8, if self.editing { col::accent() } else { col::fg() }, if self.editing { 220 } else { 34 });
        let shown = if self.input.is_empty() && !self.editing { String::from("Search or enter address") } else { self.input.clone() };
        let tc = if self.input.is_empty() && !self.editing { col::faint() } else { col::fg() };
        let tw = gfx::text_width(&shown);
        let tx = if tw > aw - 24 { ax + aw - 12 - tw } else { ax + 12 };
        let ac = c.clipped(ax + 4, ay, aw - 8, ah);
        if self.editing && self.sel_all && !self.input.is_empty() {
            ac.fill_round(tx - 2, ay + 5, tw + 4, ah - 10, 4, col::accent(), 70);
        }
        ac.text_center_y(tx, ay, ah, &shown, tc);
        if self.editing && focused && (self.now / 530) % 2 == 0 {
            let cw = gfx::text_width(&self.input[..self.cursor.min(self.input.len())]);
            c.fill_rect(tx + cw, ay + 7, 2, ah - 14, col::accent());
        }
        if self.loading.is_some() {
            let t = (self.now % 1200) as i32;
            let bw = c.w / 3;
            let x = (c.w + bw) * t / 1200 - bw;
            let l = c.clipped(0, TOOL_H - 2, c.w, 2);
            l.fill_rect(x, TOOL_H - 2, bw, 2, col::accent());
        }
        let sy = c.h - STATUS_H;
        c.fill_rect(0, sy, c.w, STATUS_H, col::panel());
        c.hspan(0, sy, c.w, col::fg(), 24);
        let st = match self.hover.and_then(|h| self.entries.get(self.idx).and_then(|e| e.doc.links.get(h as usize))) {
            Some(l) => l.clone(),
            None => self.status.clone(),
        };
        let secure = self.entries.get(self.idx).filter(|e| e.url.starts_with("https://") && !e.error).map(|e| e.verified);
        let mut st = st;
        while gfx::text_width_sz(&st, 12, false) > c.w - 24 && st.len() > 4 {
            st.pop();
        }
        c.text_sz(12, sy + 5, &st, col::dim(), 12, false);
        if let Some(v) = secure {
            let tls = self.entries.get(self.idx).map(|e| e.tls).unwrap_or("");
            let n = if v {
                if tls.is_empty() { String::from("secure - certificate verified") } else { format!("secure - certificate verified ({})", tls) }
            } else {
                String::from("encrypted - certificate NOT verified")
            };
            let nw = gfx::text_width_sz(&n, 12, false);
            c.text_sz(c.w - nw - 14, sy + 5, &n, if v { col::dim() } else { col::danger() }, 12, false);
        }
    }
}
