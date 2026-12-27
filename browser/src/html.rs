use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::css::{self, Align, Disp, El, Rule, Style, Track};

#[derive(Clone)]
pub struct Span {
    pub text: String,
    pub bold: bool,
    pub mono: bool,
    pub link: Option<u16>,
    pub color: Option<u32>,
    pub size: Option<u16>,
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
    Field(u16),
    Grid(u16),
}

#[derive(Clone)]
pub struct Block {
    pub kind: Kind,
    pub spans: Vec<Span>,
    pub indent: u8,
    pub bullet: String,
    pub bg: Option<u32>,
    pub align: Align,
    pub mt: Option<i16>,
    pub mb: Option<i16>,
    pub ml: i16,
    pub label: bool,
}

impl Block {
    pub fn plain(kind: Kind, spans: Vec<Span>, indent: u8, bullet: String) -> Block {
        Block { kind, spans, indent, bullet, bg: None, align: Align::Left, mt: None, mb: None, ml: 0, label: false }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum GridKind {
    Table,
    Flex,
    Cols,
}

#[derive(Clone)]
pub struct Cell {
    pub blocks: Vec<Block>,
    pub bg: Option<u32>,
    pub span: u8,
    pub grow: u8,
    pub header: bool,
    pub width: Option<(u16, bool)>,
}

impl Cell {
    fn new() -> Cell {
        Cell { blocks: Vec::new(), bg: None, span: 1, grow: 0, header: false, width: None }
    }
}

#[derive(Clone)]
pub struct Grid {
    pub kind: GridKind,
    pub rows: Vec<Vec<Cell>>,
    pub border: bool,
    pub gap: i16,
    pub justify: u8,
    pub wrap: bool,
    pub tracks: Vec<Track>,
    pub auto_min: u16,
    pub center: bool,
    pub width: Option<(u16, bool)>,
}

struct Open {
    grid: Grid,
    saved: Vec<Block>,
    stray: Vec<Block>,
    cell: Option<Cell>,
    anon: bool,
    row: Vec<Cell>,
    depth: usize,
    base: usize,
}

const MAX_GRIDS: usize = 300;
const MAX_NEST: usize = 5;

#[derive(Clone, Copy, PartialEq)]
pub enum FieldKind {
    Text,
    Password,
    TextArea,
    Checkbox,
    Radio,
    Submit,
    Select,
    Hidden,
}

#[derive(Clone)]
pub struct Field {
    pub form: u16,
    pub kind: FieldKind,
    pub name: String,
    pub value: String,
    pub placeholder: String,
    pub checked: bool,
    pub options: Vec<(String, String)>,
    pub size: u16,
    pub rows: u16,
    pub inline: bool,
}

impl Field {
    fn new(kind: FieldKind) -> Field {
        Field { form: NO_FORM, kind, name: String::new(), value: String::new(), placeholder: String::new(), checked: false, options: Vec::new(), size: 0, rows: 0, inline: false }
    }
}

#[derive(Clone)]
pub struct Form {
    pub action: String,
    pub post: bool,
}

pub const NO_FORM: u16 = u16::MAX;
const MAX_FIELDS: usize = 200;
const MAX_VALUE: usize = 8192;

#[derive(Default)]
pub struct Doc {
    pub bg: Option<u32>,
    pub text: Option<u32>,
    pub title: String,
    pub blocks: Vec<Block>,
    pub links: Vec<String>,
    pub images: Vec<ImgRef>,
    pub forms: Vec<Form>,
    pub fields: Vec<Field>,
    pub sheets: Vec<String>,
    pub grids: Vec<Grid>,
    pub sheet_media: Vec<String>,
    pub media_w: i32,
    pub media_breaks: Vec<i32>,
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
            d.blocks.push(Block::plain(*k, alloc::vec![Span { text: t.to_string(), bold: false, mono: false, link: None, color: None, size: None }], 0, String::new()));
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
    rules: Vec<Rule>,
    stack: Vec<El>,
    form: Option<u16>,
    since_field: bool,
    sel: Option<usize>,
    opt: Option<(Option<String>, bool, String)>,
    btn: Option<usize>,
    open_grids: Vec<Open>,
    env: css::Env,
}

fn flag(attrs: &str, name: &str) -> bool {
    attrs.split_whitespace().any(|t| t.split('=').next().map(|n| n.eq_ignore_ascii_case(name)).unwrap_or(false))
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
    fn grid_base(&self) -> usize {
        self.open_grids.last().map(|g| g.base).unwrap_or(0)
    }

    fn start_grid(&mut self, grid: Grid) {
        self.flush();
        let saved = core::mem::take(&mut self.doc.blocks);
        let depth = self.stack.len();
        self.open_grids.push(Open { grid, saved, stray: Vec::new(), cell: None, anon: false, row: Vec::new(), depth, base: depth });
    }

    fn begin_cell(&mut self, cell: Cell, anon: bool) {
        self.end_cell();
        self.flush();
        if let Some(g) = self.open_grids.last_mut() {
            g.stray.extend(core::mem::take(&mut self.doc.blocks));
            g.cell = Some(cell);
            g.anon = anon;
        }
    }

    fn end_cell(&mut self) {
        if self.open_grids.last().map(|g| g.cell.is_none()).unwrap_or(true) {
            return;
        }
        self.flush();
        let blocks = core::mem::take(&mut self.doc.blocks);
        let Some(g) = self.open_grids.last_mut() else { return };
        if let Some(mut c) = g.cell.take() {
            c.blocks = blocks;
            if c.header && g.grid.kind == GridKind::Table {
                self.bold = self.bold.saturating_sub(1);
            }
            if !c.blocks.is_empty() || g.grid.kind == GridKind::Table {
                g.row.push(c);
            }
        }
        g.anon = false;
    }

    fn end_row(&mut self) {
        self.end_cell();
        if let Some(g) = self.open_grids.last_mut() {
            if !g.row.is_empty() {
                let r = core::mem::take(&mut g.row);
                g.grid.rows.push(r);
            }
        }
    }

    fn end_grid(&mut self) {
        self.end_row();
        let Some(mut g) = self.open_grids.pop() else { return };
        if g.grid.kind != GridKind::Table && !g.row.is_empty() {
            g.grid.rows.push(core::mem::take(&mut g.row));
        }
        self.doc.blocks = g.saved;
        self.doc.blocks.append(&mut g.stray);
        if g.grid.rows.is_empty() || self.doc.grids.len() >= MAX_GRIDS {
            return;
        }
        let id = self.doc.grids.len() as u16;
        self.doc.grids.push(g.grid);
        let indent = (self.lists.len() as u8).min(6) + self.quote.min(3) as u8;
        self.doc.blocks.push(Block::plain(Kind::Grid(id), Vec::new(), indent, String::new()));
    }

    fn end_grids_to(&mut self, depth: usize) {
        while self.open_grids.last().map(|g| g.depth > depth).unwrap_or(false) {
            self.end_grid();
        }
        if depth == 0 {
            while !self.open_grids.is_empty() {
                self.end_grid();
            }
        }
    }

    fn flex_slot(&self) -> bool {
        match self.open_grids.last() {
            Some(g) => g.grid.kind != GridKind::Table && self.stack.len() == g.depth,
            None => false,
        }
    }

    fn add_field(&mut self, mut f: Field) {
        if self.doc.fields.len() >= MAX_FIELDS {
            return;
        }
        f.form = self.form.unwrap_or(NO_FORM);
        f.value.truncate(MAX_VALUE);
        let id = self.doc.fields.len() as u16;
        if f.kind == FieldKind::Hidden {
            self.doc.fields.push(f);
            return;
        }
        let continues = !self.since_field && self.doc.blocks.last().map(|b| matches!(b.kind, Kind::Field(_)) || b.label).unwrap_or(false);
        f.inline = continues && (self.cur.is_empty() || self.after_toggle());
        self.flush();
        self.doc.fields.push(f);
        let indent = (self.lists.len() as u8).min(6) + self.quote.min(3) as u8;
        self.doc.blocks.push(Block::plain(Kind::Field(id), Vec::new(), indent, String::new()));
        self.since_field = false;
    }

    fn end_option(&mut self) {
        let (Some((value, selected, text)), Some(si)) = (self.opt.take(), self.sel) else { return };
        let label = text.split_whitespace().collect::<Vec<_>>().join(" ");
        let value = value.unwrap_or_else(|| label.clone());
        let f = &mut self.doc.fields[si];
        if selected || f.options.is_empty() && f.value.is_empty() {
            f.value = value.clone();
        }
        if f.options.len() < 200 {
            f.options.push((value, label));
        }
    }

    fn after_toggle(&self) -> bool {
        match self.doc.blocks.last().map(|b| b.kind) {
            Some(Kind::Field(id)) => matches!(self.doc.fields[id as usize].kind, FieldKind::Checkbox | FieldKind::Radio),
            _ => false,
        }
    }

    fn flush(&mut self) {
        let label = !self.since_field && self.after_toggle() && self.heading.is_none() && self.pre == 0 && self.item.is_none();
        self.since_field = true;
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
        let mut blk = Block::plain(kind, spans, (self.lists.len() as u8).min(6) + self.quote.min(3) as u8, item.unwrap_or_default());
        self.style_block(&mut blk);
        if label && kind == Kind::Para {
            blk.label = true;
            self.since_field = false;
        }
        self.doc.blocks.push(blk);
    }

    fn style_block(&self, blk: &mut Block) {
        let mut ml = 0i32;
        let base = self.grid_base();
        for e in self.stack.iter().skip(base) {
            if !matches!(e.tag.as_str(), "html" | "body" | "ul" | "ol") {
                ml += e.style.ml.unwrap_or(0) as i32;
            }
        }
        blk.ml = ml.clamp(0, 300) as i16;
        for e in self.stack.iter().rev() {
            if e.tag != "html" && e.tag != "body" {
                if let Some(b) = e.style.bg {
                    blk.bg = Some(b);
                    break;
                }
            }
        }
        if let Some(e) = self.stack.last() {
            blk.align = e.style.align.unwrap_or(if self.stack.iter().skip(base).any(|x| x.tag == "th") { Align::Center } else { Align::Left });
            if matches!(e.tag.as_str(), "p" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "li" | "blockquote" | "pre" | "dd" | "dt") {
                blk.mt = e.style.mt;
                blk.mb = e.style.mb;
            }
        }
    }

    fn push_text(&mut self, t: &str) {
        if t.is_empty() {
            return;
        }
        let bold = self.bold > 0 || self.heading.is_some() || self.stack.last().map(|e| e.style.bold == Some(true)).unwrap_or(false);
        let mono = self.mono > 0 || self.pre > 0;
        let link = self.link;
        let (color_now, size_now) = match self.stack.last() {
            Some(e) => (e.style.color, e.style.size.filter(|_| self.heading.is_none())),
            None => (None, None),
        };
        if let Some(l) = self.cur.last_mut() {
            if l.bold == bold && l.mono == mono && l.link == link && l.color == color_now && l.size == size_now {
                l.text.push_str(t);
                return;
            }
        }
        self.cur.push(Span { text: t.to_string(), bold, mono, link, color: color_now, size: size_now });
    }

    fn text(&mut self, raw: &str) {
        if self.skip.is_some() {
            return;
        }
        let t = ascii(&decode_entities(raw));
        if self.flex_slot() && self.open_grids.last().map(|g| g.cell.is_none()).unwrap_or(false) && !t.trim().is_empty() && self.opt.is_none() && !self.in_title {
            self.begin_cell(Cell::new(), true);
        }
        if let Some(o) = self.opt.as_mut() {
            o.2.push_str(&t);
            return;
        }
        if let Some(bi) = self.btn {
            let f = &mut self.doc.fields[bi];
            if f.placeholder.len() < 80 {
                f.placeholder.push_str(&t);
            }
            return;
        }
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
        let mut pending: Option<El> = None;
        let mut want: Option<Grid> = None;
        if !matches!(name, "br" | "hr" | "img" | "input" | "meta" | "link" | "area" | "base" | "col" | "embed" | "source" | "wbr" | "param" | "track") && self.stack.len() < 200 {
            let el = El {
                tag: name.to_string(),
                id: attr(attrs, "id").unwrap_or_default(),
                classes: attr(attrs, "class").map(|c| c.split_whitespace().map(|x| x.to_string()).collect()).unwrap_or_default(),
                style: Style::default(),
            };
            let parent = self.stack.last().map(|e| e.style.clone()).unwrap_or_default();
            self.stack.push(el);
            let st = css::compute(&self.rules, &self.stack, attr(attrs, "style").as_deref(), &parent);
            let mut el = self.stack.pop().unwrap();
            if st.hidden && !matches!(name, "html" | "body" | "head") {
                self.skip = Some((name.to_string(), 1));
                return;
            }
            if name == "body" || name == "html" {
                if st.bg.is_some() {
                    self.doc.bg = st.bg;
                }
                if st.color.is_some() {
                    self.doc.text = st.color;
                }
            }
            if self.open_grids.len() < MAX_NEST && self.doc.grids.len() + self.open_grids.len() < MAX_GRIDS {
                let kind = if name == "table" {
                    Some(GridKind::Table)
                } else if st.disp == Disp::Flex && !st.column {
                    Some(GridKind::Flex)
                } else if st.disp == Disp::Grid && (!st.tracks.is_empty() || st.auto_min > 0) {
                    Some(GridKind::Cols)
                } else {
                    None
                };
                if let Some(kind) = kind {
                    let wattr = attr(attrs, "width").and_then(|w| {
                        let w = w.trim().to_string();
                        if let Some(p) = w.strip_suffix('%') { p.trim().parse::<u16>().ok().map(|v| (v.min(100), true)) } else { w.trim_end_matches("px").parse::<u16>().ok().map(|v| (v, false)) }
                    });
                    let center = st.center || attr(attrs, "align").map(|a| a.trim().eq_ignore_ascii_case("center")).unwrap_or(false);
                    let border = st.border || attr(attrs, "border").map(|b| b.trim() != "0").unwrap_or_else(|| flag(attrs, "border"));
                    want = Some(Grid { kind, rows: Vec::new(), border, gap: st.gap, justify: st.justify, wrap: st.wrap, tracks: st.tracks.clone(), auto_min: st.auto_min, center, width: st.width.or(wattr) });
                }
            }
            el.style = st;
            pending = Some(el);
        }
        let mut slot_started = false;
        if want.is_none() && self.flex_slot() && !matches!(name, "br" | "script" | "style" | "link" | "meta" | "head" | "title" | "base" | "td" | "th" | "tr") {
            let grow = pending.as_ref().map(|e| e.style.grow).unwrap_or(0);
            let bg = pending.as_ref().and_then(|e| e.style.bg);
            let width = pending.as_ref().and_then(|e| e.style.width);
            let mut c = Cell::new();
            c.grow = grow;
            c.bg = bg;
            c.width = width;
            self.begin_cell(c, false);
            slot_started = true;
        }
        match name {
            "head" | "script" | "style" | "noscript" | "svg" | "canvas" | "iframe" | "object" | "template" | "textarea" => {
                if name == "textarea" {
                    let mut f = Field::new(FieldKind::TextArea);
                    f.name = attr(attrs, "name").unwrap_or_default();
                    f.placeholder = ascii(&attr(attrs, "placeholder").unwrap_or_default());
                    f.rows = attr(attrs, "rows").and_then(|v| v.trim().parse().ok()).unwrap_or(0);
                    f.size = attr(attrs, "cols").and_then(|v| v.trim().parse().ok()).unwrap_or(0);
                    self.add_field(f);
                }
                if name != "head" {
                    self.skip = Some((name.to_string(), 1));
                }
            }
            "form" => {
                self.flush();
                if self.doc.forms.len() < 50 {
                    let action = attr(attrs, "action").map(|a| a.trim().to_string()).unwrap_or_default();
                    let action = if action.is_empty() { self.base.clone() } else { net::url::join(&self.base, &action) };
                    let post = attr(attrs, "method").map(|m| m.trim().eq_ignore_ascii_case("post")).unwrap_or(false);
                    self.doc.forms.push(Form { action, post });
                    self.form = Some((self.doc.forms.len() - 1) as u16);
                }
            }
            "input" => {
                let ty = attr(attrs, "type").unwrap_or_default().trim().to_ascii_lowercase();
                let kind = match ty.as_str() {
                    "hidden" => Some(FieldKind::Hidden),
                    "password" => Some(FieldKind::Password),
                    "checkbox" => Some(FieldKind::Checkbox),
                    "radio" => Some(FieldKind::Radio),
                    "submit" | "image" => Some(FieldKind::Submit),
                    "button" | "reset" | "file" => None,
                    _ => Some(FieldKind::Text),
                };
                if let Some(kind) = kind {
                    let mut f = Field::new(kind);
                    f.name = attr(attrs, "name").unwrap_or_default();
                    f.value = ascii(&attr(attrs, "value").unwrap_or_default());
                    f.placeholder = ascii(&attr(attrs, "placeholder").unwrap_or_default());
                    f.size = attr(attrs, "size").and_then(|v| v.trim().parse().ok()).unwrap_or(0);
                    f.checked = flag(attrs, "checked");
                    if kind == FieldKind::Submit {
                        f.placeholder = if !f.value.is_empty() { f.value.clone() } else { ascii(&attr(attrs, "alt").unwrap_or_default()) };
                        if f.placeholder.trim().is_empty() {
                            f.placeholder = "Submit".to_string();
                        }
                    }
                    if matches!(kind, FieldKind::Checkbox | FieldKind::Radio) && f.value.is_empty() {
                        f.value = "on".to_string();
                    }
                    self.add_field(f);
                }
            }
            "select" => {
                self.end_option();
                let mut f = Field::new(FieldKind::Select);
                f.name = attr(attrs, "name").unwrap_or_default();
                self.add_field(f);
                self.sel = Some(self.doc.fields.len() - 1);
            }
            "option" => {
                self.end_option();
                if self.sel.is_some() {
                    self.opt = Some((attr(attrs, "value"), flag(attrs, "selected"), String::new()));
                }
            }
            "button" => {
                let ty = attr(attrs, "type").unwrap_or_default().trim().to_ascii_lowercase();
                if ty == "submit" || ty.is_empty() {
                    let mut f = Field::new(FieldKind::Submit);
                    f.name = attr(attrs, "name").unwrap_or_default();
                    f.value = ascii(&attr(attrs, "value").unwrap_or_default());
                    self.add_field(f);
                    self.btn = Some(self.doc.fields.len() - 1);
                } else {
                    self.skip = Some(("button".to_string(), 1));
                }
            }
            "link" => {
                let rel = attr(attrs, "rel").unwrap_or_default().to_ascii_lowercase();
                let media_text = attr(attrs, "media").unwrap_or_default();
                let media_ok = {
                    let m = media_text.to_ascii_lowercase();
                    m.trim().is_empty() || m.contains("screen") || m.contains("all") || m.contains('(')
                };
                if rel.split_whitespace().any(|r| r == "stylesheet") && !rel.contains("alternate") && media_ok && self.doc.sheets.len() < 4 {
                    if let Some(h) = attr(attrs, "href") {
                        let h = h.trim();
                        if !h.is_empty() && !h.starts_with("data:") {
                            self.doc.sheets.push(net::url::join(&self.base, h));
                            self.doc.sheet_media.push(media_text.trim().to_string());
                        }
                    }
                }
            }
            "title" => self.in_title = true,
            "p" | "div" | "section" | "article" | "header" | "footer" | "nav" | "main" | "aside" | "fieldset" | "table" | "thead" | "tbody" | "tfoot" | "figure" | "figcaption" | "address" | "dl" | "dt" | "dd" | "details" | "summary" | "caption" => self.flush(),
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
                self.doc.blocks.push(Block::plain(Kind::Rule, Vec::new(), 0, String::new()));
            }
            "br" => {
                if self.pre > 0 || !self.cur.is_empty() {
                    self.push_text("\n");
                }
            }
            "tr" => {
                if self.open_grids.last().map(|g| g.grid.kind == GridKind::Table).unwrap_or(false) {
                    self.end_row();
                } else {
                    self.flush();
                }
            }
            "td" | "th" => {
                if self.open_grids.last().map(|g| g.grid.kind == GridKind::Table).unwrap_or(false) {
                    let mut c = Cell::new();
                    c.header = name == "th";
                    c.bg = pending.as_ref().and_then(|e| e.style.bg);
                    c.span = attr(attrs, "colspan").and_then(|v| v.trim().parse::<u8>().ok()).unwrap_or(1).clamp(1, 20);
                    c.width = pending.as_ref().and_then(|e| e.style.width).or_else(|| {
                        attr(attrs, "width").and_then(|w| {
                            let w = w.trim().to_string();
                            if let Some(p) = w.strip_suffix('%') { p.trim().parse::<u16>().ok().map(|v| (v.min(100), true)) } else { w.trim_end_matches("px").parse::<u16>().ok().map(|v| (v, false)) }
                        })
                    });
                    if c.header {
                        self.bold += 1;
                    }
                    self.begin_cell(c, false);
                } else if !self.cur.is_empty() {
                    self.push_text("   ");
                }
            }
            "b" | "strong" => self.bold += 1,
            "code" | "tt" | "kbd" | "samp" | "var" => self.mono += 1,
            "a" => {
                if let Some(h) = attr(attrs, "href") {
                    let h = h.trim();
                    if !h.is_empty() && !h.starts_with("javascript:") && !h.starts_with("mailto:") && !h.starts_with('#') {
                        let full = net::url::join(&self.base, h);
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
                    && !lower.contains(".avif")
                    && self.doc.images.len() < 40;
                let num = |n: &str| attr(attrs, n).and_then(|v| v.trim().trim_end_matches("px").parse::<u16>().ok()).unwrap_or(0);
                if usable {
                    self.flush();
                    let url = net::url::join(&self.base, src);
                    let id = self.doc.images.len() as u16;
                    self.doc.images.push(ImgRef { url, w: num("width"), h: num("height") });
                    let mut blk = Block::plain(Kind::Image(id), alloc::vec![Span { text: alt, bold: false, mono: false, link: self.link, color: None, size: None }], self.quote.min(6) as u8, String::new());
                    blk.align = self.stack.last().and_then(|e| e.style.align).unwrap_or(Align::Left);
                    self.doc.blocks.push(blk);
                } else if !alt.is_empty() {
                    self.push_text(&format!("[{}]", alt));
                }
            }
            _ => {}
        }
        let mut pushed = false;
        if self.skip.is_none() {
            if let Some(el) = pending {
                self.stack.push(el);
                pushed = true;
            }
        }
        if let Some(g) = want {
            if pushed {
                self.start_grid(g);
            }
        }
        if slot_started && !pushed {
            self.end_cell();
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
            "tr" => {
                if self.open_grids.last().map(|g| g.grid.kind == GridKind::Table).unwrap_or(false) {
                    self.end_row();
                } else {
                    self.flush();
                }
            }
            "td" | "th" => {
                if self.open_grids.last().map(|g| g.grid.kind == GridKind::Table).unwrap_or(false) {
                    self.end_cell();
                }
            }
            "form" => {
                self.flush();
                self.form = None;
            }
            "option" => self.end_option(),
            "select" => {
                self.end_option();
                self.sel = None;
            }
            "button" => {
                if let Some(bi) = self.btn.take() {
                    let f = &mut self.doc.fields[bi];
                    let label = f.placeholder.split_whitespace().collect::<Vec<_>>().join(" ");
                    f.placeholder = if !label.is_empty() { label } else if !f.value.is_empty() { f.value.clone() } else { "Submit".to_string() };
                }
            }
            "p" | "div" | "section" | "article" | "header" | "footer" | "nav" | "main" | "aside" | "fieldset" | "table" | "thead" | "tbody" | "tfoot" | "figure" | "figcaption" | "address" | "dl" | "dt" | "dd" | "details" | "summary" | "caption" | "li" => self.flush(),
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
        if let Some(p) = self.stack.iter().rposition(|e| e.tag == name) {
            self.end_grids_to(p);
            self.stack.truncate(p);
            if self.flex_slot() && self.open_grids.last().map(|g| g.cell.is_some()).unwrap_or(false) {
                self.end_cell();
            }
        }
    }
}

fn find_ci(h: &[u8], from: usize, needle: &[u8]) -> Option<usize> {
    if from >= h.len() {
        return None;
    }
    h[from..].windows(needle.len()).position(|w| w.eq_ignore_ascii_case(needle)).map(|p| p + from)
}

pub fn parse(html: &str, base: &str, env: css::Env) -> Doc {
    parse_with(html, base, &[], env)
}

pub fn parse_with(html: &str, base: &str, sheets: &[(String, String)], env: css::Env) -> Doc {
    let width = env.width;
    let mut b = B { doc: Doc::default(), cur: Vec::new(), bold: 0, mono: 0, link: None, pre: 0, heading: None, lists: Vec::new(), quote: 0, item: None, in_title: false, skip: None, base: base.to_string(), rules: Vec::new(), stack: Vec::new(), form: None, since_field: true, sel: None, opt: None, btn: None, open_grids: Vec::new(), env };
    b.doc.media_w = width;
    for (media, sheet) in sheets {
        if media.trim().is_empty() {
            css::parse_sheet(sheet, &mut b.rules, &mut b.env);
        } else {
            let wrapped = format!("@media {} {{ {} }}", media, sheet);
            css::parse_sheet(&wrapped, &mut b.rules, &mut b.env);
        }
    }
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
                    if matches!(name.as_str(), "script" | "style" | "textarea") && b.skip.is_some() {
                        let end_tag = format!("</{}", name);
                        let end = find_ci(s, i, end_tag.as_bytes()).unwrap_or(s.len());
                        if name == "textarea" {
                            if let Ok(t) = core::str::from_utf8(&s[i..end]) {
                                let t = t.strip_prefix("\r\n").or_else(|| t.strip_prefix('\n')).unwrap_or(t);
                                if let Some(f) = b.doc.fields.last_mut() {
                                    f.value = ascii(&decode_entities(t));
                                    f.value.truncate(MAX_VALUE);
                                }
                            }
                        }
                        if name == "style" {
                            let media = attr(attrs, "media").unwrap_or_default();
                            let mut env = core::mem::replace(&mut b.env, css::Env::new(0, true));
                            let media_ok = css::media_matches(&media, &mut env);
                            b.env = env;
                            if media_ok {
                                if let Ok(t) = core::str::from_utf8(&s[i..end]) {
                                    let mut env = core::mem::replace(&mut b.env, css::Env::new(0, true));
                                    css::parse_sheet(t, &mut b.rules, &mut env);
                                    b.env = env;
                                }
                            }
                        }
                        i = end;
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
    b.end_grids_to(0);
    b.flush();
    b.doc.media_breaks = core::mem::take(&mut b.env.breaks);
    b.doc.title = b.doc.title.trim().to_string();
    b.doc
}
