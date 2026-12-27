use alloc::string::{String, ToString};
use alloc::vec::Vec;

const MAX_RULES: usize = 2500;
const MAX_SHEET: usize = 160 * 1024;

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Align {
    #[default]
    Left,
    Center,
    Right,
}

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Disp {
    #[default]
    Block,
    Flex,
    Grid,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Track {
    Fr(u16),
    Px(u16),
}

#[derive(Clone, Default)]
pub struct Style {
    pub disp: Disp,
    pub column: bool,
    pub wrap: bool,
    pub grow: u8,
    pub gap: i16,
    pub justify: u8,
    pub tracks: Vec<Track>,
    pub auto_min: u16,
    pub center: bool,
    pub border: bool,
    pub width: Option<(u16, bool)>,
    pub color: Option<u32>,
    pub bg: Option<u32>,
    pub size: Option<u16>,
    pub bold: Option<bool>,
    pub align: Option<Align>,
    pub hidden: bool,
    pub mt: Option<i16>,
    pub mb: Option<i16>,
    pub ml: Option<i16>,
}

impl Style {
    pub fn inherit(parent: &Style) -> Style {
        Style { color: parent.color, size: parent.size, bold: parent.bold, align: parent.align, ..Default::default() }
    }
}

pub struct El {
    pub tag: String,
    pub id: String,
    pub classes: Vec<String>,
    pub style: Style,
}

#[derive(Clone, Copy, PartialEq)]
enum Comb {
    Descendant,
    Child,
}

#[derive(Default)]
struct Simple {
    tag: Option<String>,
    id: Option<String>,
    classes: Vec<String>,
}

struct Sel {
    parts: Vec<(Comb, Simple)>,
}

pub struct Rule {
    sel: Sel,
    decls: Vec<(String, String)>,
    spec: u32,
    order: u32,
}

fn strip_comments(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find("/*") {
        out.push_str(&rest[..i]);
        match rest[i + 2..].find("*/") {
            Some(j) => rest = &rest[i + 2 + j + 2..],
            None => return out,
        }
    }
    out.push_str(rest);
    out
}

fn parse_simple(tok: &str) -> Option<Simple> {
    let mut s = Simple::default();
    let b = tok.as_bytes();
    let mut i = 0;
    while i < b.len() {
        let start = i;
        let kind = b[i];
        if kind == b'.' || kind == b'#' {
            i += 1;
        }
        let ns = i;
        while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'-' || b[i] == b'_' || b[i] == b'*') {
            i += 1;
        }
        if i == ns {
            return None;
        }
        let name = tok[ns..i].to_ascii_lowercase();
        match kind {
            b'.' => s.classes.push(tok[ns..i].to_string()),
            b'#' => s.id = Some(tok[ns..i].to_string()),
            _ if start == 0 => {
                if name != "*" {
                    s.tag = Some(name);
                }
            }
            _ => return None,
        }
    }
    Some(s)
}

fn parse_selector(text: &str) -> Option<Sel> {
    let t = text.trim();
    if t.is_empty() || t.contains([':', '[', '+', '~', '@', '(']) {
        return None;
    }
    let spaced = t.replace('>', " > ");
    let mut parts: Vec<(Comb, Simple)> = Vec::new();
    let mut comb = Comb::Descendant;
    for tok in spaced.split_whitespace() {
        if tok == ">" {
            comb = Comb::Child;
            continue;
        }
        parts.push((comb, parse_simple(tok)?));
        comb = Comb::Descendant;
    }
    if parts.is_empty() { None } else { Some(Sel { parts }) }
}

fn specificity(sel: &Sel) -> u32 {
    let mut s = 0;
    for (_, p) in &sel.parts {
        s += p.id.is_some() as u32 * 10000 + p.classes.len() as u32 * 100 + p.tag.is_some() as u32;
    }
    s
}

pub fn parse_decls(body: &str) -> Vec<(String, String)> {
    let mut v = Vec::new();
    for d in body.split(';') {
        let Some((k, val)) = d.split_once(':') else { continue };
        let val = val.trim().trim_end_matches("!important").trim();
        let k = k.trim().to_ascii_lowercase();
        if !k.is_empty() && !val.is_empty() {
            v.push((k, val.to_string()));
        }
    }
    v
}

pub struct Env {
    pub width: i32,
    pub dark: bool,
    pub breaks: Vec<i32>,
}

impl Env {
    pub fn new(width: i32, dark: bool) -> Env {
        Env { width, dark, breaks: Vec::new() }
    }
}

fn media_length(v: &str) -> Option<i32> {
    let v = v.trim();
    if v == "0" {
        return Some(0);
    }
    length(v, 16)
}

fn feature(f: &str, env: &mut Env) -> bool {
    let f = f.trim();
    for op in ["<=", ">=", "<", ">", "="] {
        if f.contains(op) {
            let parts: Vec<&str> = f.split(op).map(|p| p.trim()).collect();
            if parts.len() == 2 {
                let (name_first, val) = if parts[0] == "width" { (true, parts[1]) } else if parts[1] == "width" { (false, parts[0]) } else { return false };
                let Some(n) = media_length(val) else { return false };
                env.breaks.push(n);
                let w = env.width;
                return match (op, name_first) {
                    ("<=", true) | (">=", false) => w <= n,
                    (">=", true) | ("<=", false) => w >= n,
                    ("<", true) | (">", false) => w < n,
                    (">", true) | ("<", false) => w > n,
                    _ => w == n,
                };
            }
            if parts.len() == 3 && parts[1] == "width" && (op == "<=" || op == "<") {
                let (Some(lo), Some(hi)) = (media_length(parts[0]), media_length(parts[2])) else { return false };
                env.breaks.push(lo);
                env.breaks.push(hi);
                let w = env.width;
                return if op == "<=" { w >= lo && w <= hi } else { w > lo && w < hi };
            }
            return false;
        }
    }
    let (name, val) = match f.split_once(':') {
        Some((n, v)) => (n.trim(), v.trim()),
        None => (f, ""),
    };
    match name {
        "min-width" | "max-width" => {
            let Some(n) = media_length(val) else { return false };
            env.breaks.push(n);
            if name == "min-width" { env.width >= n } else { env.width <= n }
        }
        "min-height" | "max-height" | "min-device-width" | "max-device-width" => true,
        "prefers-color-scheme" => (val == "dark") == env.dark && (val == "dark" || val == "light"),
        "prefers-reduced-motion" | "prefers-contrast" | "prefers-reduced-transparency" | "forced-colors" | "inverted-colors" => val == "no-preference" || val == "none",
        "orientation" => val == "landscape",
        "hover" | "any-hover" => val == "hover",
        "pointer" | "any-pointer" => val == "fine",
        "color" | "monochrome" => name == "color",
        "min-resolution" | "-webkit-min-device-pixel-ratio" | "min--moz-device-pixel-ratio" => val.trim_end_matches("dppx").trim_end_matches('x').trim().parse::<f32>().map(|v| v <= 1.0).unwrap_or(false),
        "max-resolution" | "-webkit-max-device-pixel-ratio" => val.trim_end_matches("dppx").trim_end_matches('x').trim().parse::<f32>().map(|v| v >= 1.0).unwrap_or(false),
        "display-mode" => val == "browser",
        _ => false,
    }
}

fn query(q: &str, env: &mut Env) -> bool {
    let mut q = q.trim().to_string();
    let mut negate = false;
    if let Some(r) = q.strip_prefix("not ") {
        negate = true;
        q = r.trim().to_string();
    }
    if let Some(r) = q.strip_prefix("only ") {
        q = r.trim().to_string();
    }
    let mut ok = true;
    let mut rest = q.as_str();
    let mut first = true;
    while !rest.trim().is_empty() {
        rest = rest.trim_start();
        if let Some(r) = rest.strip_prefix("and ").or_else(|| rest.strip_prefix("and(")) {
            rest = if rest.starts_with("and(") { &rest[3..] } else { r };
            continue;
        }
        if rest.starts_with('(') {
            let mut depth = 0;
            let mut end = rest.len();
            for (i, ch) in rest.char_indices() {
                match ch {
                    '(' => depth += 1,
                    ')' => {
                        depth -= 1;
                        if depth == 0 {
                            end = i;
                            break;
                        }
                    }
                    _ => {}
                }
            }
            let inner = &rest[1..end.min(rest.len())];
            let inner_ok = if inner.trim_start().starts_with('(') || inner.trim_start().starts_with("not ") {
                let t = inner.trim();
                if let Some(r) = t.strip_prefix("not ") { !query(r, env) } else { query(t, env) }
            } else {
                feature(inner, env)
            };
            ok &= inner_ok;
            rest = rest.get(end + 1..).unwrap_or("");
        } else {
            let end = rest.find(|c: char| c.is_whitespace() || c == '(').unwrap_or(rest.len());
            let word = &rest[..end];
            if first {
                ok &= matches!(word, "screen" | "all");
            } else if word != "and" {
                ok = false;
            }
            rest = &rest[end..];
        }
        first = false;
    }
    ok != negate
}

pub fn media_matches(cond: &str, env: &mut Env) -> bool {
    let c = cond.trim().to_ascii_lowercase();
    if c.is_empty() {
        return true;
    }
    let mut parts: Vec<&str> = Vec::new();
    let mut depth = 0;
    let mut start = 0;
    for (i, ch) in c.char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(&c[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(&c[start..]);
    let mut any = false;
    for p in parts {
        if query(p, env) {
            any = true;
        }
    }
    any
}

pub fn parse_sheet(text: &str, rules: &mut Vec<Rule>, env: &mut Env) {
    let text = strip_comments(&text[..text.len().min(MAX_SHEET)]);
    parse_into(&text, rules, env, 0);
    rules.sort_by_key(|r| (r.spec, r.order));
}

fn parse_into(text: &str, rules: &mut Vec<Rule>, env: &mut Env, depth: u8) {
    let b = text.as_bytes();
    let mut i = 0;
    while i < b.len() && rules.len() < MAX_RULES {
        let rest = text[i..].trim_start();
        let skipped = text[i..].len() - rest.len();
        if rest.starts_with('@') {
            let semi = rest.find(';');
            let brace = rest.find('{');
            if let Some(sc) = semi {
                if brace.map(|b| sc < b).unwrap_or(true) {
                    i += skipped + sc + 1;
                    continue;
                }
            }
        }
        let Some(open) = text[i..].find('{').map(|p| p + i) else { break };
        let head = text[i..open].trim();
        let mut level = 1;
        let mut j = open + 1;
        while j < b.len() && level > 0 {
            match b[j] {
                b'{' => level += 1,
                b'}' => level -= 1,
                _ => {}
            }
            j += 1;
        }
        let body = &text[open + 1..j.saturating_sub(1).max(open + 1)];
        i = j;
        if head.starts_with('@') {
            let lower = head.to_ascii_lowercase();
            if depth < 4 {
                if let Some(cond) = lower.strip_prefix("@media") {
                    if media_matches(cond, env) {
                        parse_into(body, rules, env, depth + 1);
                    }
                } else if lower.starts_with("@supports") || lower.starts_with("@layer") || lower.starts_with("@container") {
                    if !lower.contains("not ") {
                        parse_into(body, rules, env, depth + 1);
                    }
                }
            }
            continue;
        }
        let decls = parse_decls(body);
        for s in head.split(',') {
            if let Some(sel) = parse_selector(s) {
                let spec = specificity(&sel);
                rules.push(Rule { sel, decls: decls.clone(), spec, order: rules.len() as u32 });
            }
        }
    }
}

fn simple_matches(s: &Simple, el: &El) -> bool {
    if let Some(t) = &s.tag {
        if *t != el.tag {
            return false;
        }
    }
    if let Some(id) = &s.id {
        if *id != el.id {
            return false;
        }
    }
    s.classes.iter().all(|c| el.classes.iter().any(|e| e == c))
}

fn matches_at(sel: &Sel, part: usize, stack: &[El], at: usize) -> bool {
    if !simple_matches(&sel.parts[part].1, &stack[at]) {
        return false;
    }
    if part == 0 {
        return true;
    }
    match sel.parts[part].0 {
        Comb::Child => at > 0 && matches_at(sel, part - 1, stack, at - 1),
        Comb::Descendant => (0..at).rev().any(|a| matches_at(sel, part - 1, stack, a)),
    }
}

pub fn compute(rules: &[Rule], stack: &[El], inline: Option<&str>, parent: &Style) -> Style {
    let mut st = Style::inherit(parent);
    let at = stack.len() - 1;
    for r in rules {
        if matches_at(&r.sel, r.sel.parts.len() - 1, stack, at) {
            for (k, v) in &r.decls {
                apply(&mut st, k, v, parent.size.unwrap_or(16));
            }
        }
    }
    if let Some(s) = inline {
        for (k, v) in parse_decls(s) {
            apply(&mut st, &k, &v, parent.size.unwrap_or(16));
        }
    }
    st
}

fn number(s: &str) -> Option<(i32, &str)> {
    let end = s.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-' || c == '+')).unwrap_or(s.len());
    let (n, unit) = s.split_at(end);
    let neg = n.starts_with('-');
    let n = n.trim_start_matches(['-', '+']);
    let (int, frac) = n.split_once('.').unwrap_or((n, ""));
    let int: i32 = if int.is_empty() { 0 } else { int.parse().ok()? };
    let f: String = frac.chars().take(2).collect();
    let f100 = match f.len() {
        0 => 0,
        1 => f.parse::<i32>().ok()? * 10,
        _ => f.parse::<i32>().ok()?,
    };
    let v = int * 100 + f100;
    Some((if neg { -v } else { v }, unit))
}

fn length(s: &str, base: u16) -> Option<i32> {
    let s = s.trim();
    if s == "0" {
        return Some(0);
    }
    let (v, unit) = number(s)?;
    match unit {
        "px" => Some(v / 100),
        "em" => Some(v * base as i32 / 100),
        "rem" => Some(v * 16 / 100),
        "pt" => Some(v * 4 / 300),
        "%" if base > 0 => None,
        _ => None,
    }
}

fn font_size(v: &str, parent: u16) -> Option<u16> {
    let px = match v {
        "xx-small" => 10,
        "x-small" => 11,
        "small" => 13,
        "medium" => 16,
        "large" => 19,
        "x-large" => 24,
        "xx-large" => 30,
        "smaller" => parent as i32 * 5 / 6,
        "larger" => parent as i32 * 6 / 5,
        _ => {
            if let Some(p) = v.strip_suffix('%') {
                let (n, _) = number(p)?;
                parent as i32 * n / 10000
            } else {
                length(v, parent)?
            }
        }
    };
    Some(px.clamp(8, 64) as u16)
}

fn named(n: &str) -> Option<u32> {
    Some(match n {
        "black" => 0x000000,
        "white" => 0xffffff,
        "red" => 0xff0000,
        "green" => 0x008000,
        "blue" => 0x0000ff,
        "yellow" => 0xffff00,
        "gray" | "grey" => 0x808080,
        "silver" => 0xc0c0c0,
        "maroon" => 0x800000,
        "purple" => 0x800080,
        "fuchsia" | "magenta" => 0xff00ff,
        "lime" => 0x00ff00,
        "olive" => 0x808000,
        "navy" => 0x000080,
        "teal" => 0x008080,
        "aqua" | "cyan" => 0x00ffff,
        "orange" => 0xffa500,
        "pink" => 0xffc0cb,
        "brown" => 0xa52a2a,
        "gold" => 0xffd700,
        "darkgray" | "darkgrey" => 0xa9a9a9,
        "lightgray" | "lightgrey" => 0xd3d3d3,
        "darkblue" => 0x00008b,
        "darkgreen" => 0x006400,
        "darkred" => 0x8b0000,
        "lightblue" => 0xadd8e6,
        "lightgreen" => 0x90ee90,
        "whitesmoke" => 0xf5f5f5,
        "beige" => 0xf5f5dc,
        "ivory" => 0xfffff0,
        "crimson" => 0xdc143c,
        "indigo" => 0x4b0082,
        "tomato" => 0xff6347,
        "coral" => 0xff7f50,
        "salmon" => 0xfa8072,
        "khaki" => 0xf0e68c,
        "tan" => 0xd2b48c,
        "navyblue" => 0x000080,
        _ => return None,
    })
}

pub fn color(v: &str) -> Option<u32> {
    let v = v.trim().to_ascii_lowercase();
    if let Some(h) = v.strip_prefix('#') {
        let d = |c: char| c.to_digit(16);
        let cs: Vec<u32> = h.chars().map(d).collect::<Option<Vec<_>>>()?;
        return match cs.len() {
            3 | 4 => Some((cs[0] * 17) << 16 | (cs[1] * 17) << 8 | cs[2] * 17),
            6 | 8 => Some(cs[0] << 20 | cs[1] << 16 | cs[2] << 12 | cs[3] << 8 | cs[4] << 4 | cs[5]),
            _ => None,
        };
    }
    if let Some(args) = v.strip_prefix("rgb").and_then(|r| r.trim_start_matches('a').strip_prefix('(')).and_then(|r| r.strip_suffix(')')) {
        let nums: Vec<i32> = args.split([',', ' ', '/']).filter(|p| !p.is_empty()).take(3).map(|p| match p.strip_suffix('%') {
            Some(n) => number(n).map(|x| x.0 * 255 / 10000),
            None => number(p).map(|x| x.0 / 100),
        }).collect::<Option<Vec<_>>>()?;
        if nums.len() < 3 {
            return None;
        }
        let c = |i: usize| nums[i].clamp(0, 255) as u32;
        return Some(c(0) << 16 | c(1) << 8 | c(2));
    }
    named(&v)
}

fn first_color(v: &str) -> Option<u32> {
    let mut depth = 0;
    let mut start = 0;
    let b = v.as_bytes();
    for i in 0..=b.len() {
        let at_end = i == b.len();
        if !at_end {
            match b[i] {
                b'(' => depth += 1,
                b')' => depth -= 1,
                _ => {}
            }
        }
        if at_end || (b[i] == b' ' && depth == 0) {
            if let Some(c) = color(&v[start..i]) {
                return Some(c);
            }
            start = i + 1;
        }
    }
    None
}

fn track(t: &str, base: u16) -> Option<Track> {
    let t = t.trim();
    if let Some(f) = t.strip_suffix("fr") {
        return f.trim().parse::<f32>().ok().map(|v| Track::Fr(((v * 4.0) as u16).max(1)));
    }
    if t.starts_with("minmax(") {
        return Some(Track::Fr(4));
    }
    if t == "auto" || t.ends_with('%') {
        return Some(Track::Fr(4));
    }
    length(t, base).map(|x| Track::Px(x.clamp(0, 4000) as u16))
}

fn margin_values(v: &str, base: u16) -> Vec<Option<i32>> {
    v.split_whitespace().take(4).map(|p| if p == "auto" { None } else { length(p, base) }).collect()
}

fn apply(st: &mut Style, k: &str, v: &str, base: u16) {
    let v = v.trim();
    let lower = v.to_ascii_lowercase();
    if k == "margin" || k == "margin-left" || k == "margin-right" {
        let parts: Vec<&str> = lower.split_whitespace().collect();
        let horizontal = match (k, parts.len()) {
            ("margin", 1) => parts[0] == "auto",
            ("margin", 2) | ("margin", 3) => parts[1] == "auto",
            ("margin", 4) => parts[1] == "auto" || parts[3] == "auto",
            ("margin", _) => false,
            _ => parts.first() == Some(&"auto"),
        };
        if horizontal {
            st.center = true;
        }
    }
    match k {
        "color" => {
            if let Some(c) = color(&lower) {
                st.color = Some(c);
            }
        }
        "background" | "background-color" => {
            st.bg = first_color(&lower);
        }
        "font-size" => {
            if let Some(s) = font_size(&lower, base) {
                st.size = Some(s);
            }
        }
        "font-weight" => {
            st.bold = match lower.as_str() {
                "bold" | "bolder" | "600" | "700" | "800" | "900" => Some(true),
                "normal" | "lighter" | "100" | "200" | "300" | "400" | "500" => Some(false),
                _ => st.bold,
            };
        }
        "text-align" => {
            st.align = match lower.as_str() {
                "center" => Some(Align::Center),
                "right" | "end" => Some(Align::Right),
                "left" | "start" => Some(Align::Left),
                _ => st.align,
            };
        }
        "display" => {
            st.hidden = lower == "none";
            st.disp = match lower.split_whitespace().next().unwrap_or("") {
                "flex" | "inline-flex" => Disp::Flex,
                "grid" | "inline-grid" => Disp::Grid,
                _ => Disp::Block,
            };
        }
        "flex-direction" => st.column = lower.starts_with("column"),
        "flex-wrap" => st.wrap = lower.starts_with("wrap"),
        "flex-flow" => {
            st.column = lower.contains("column");
            st.wrap = lower.contains("wrap") && !lower.contains("nowrap");
        }
        "flex-grow" => st.grow = lower.parse::<f32>().map(|g| g.clamp(0.0, 9.0) as u8).unwrap_or(0),
        "flex" => {
            let first = lower.split_whitespace().next().unwrap_or("");
            st.grow = match first {
                "auto" => 1,
                "none" | "initial" => 0,
                f => f.parse::<f32>().map(|g| (g.clamp(0.0, 9.0) + 0.99) as u8).unwrap_or(0),
            };
        }
        "gap" | "column-gap" | "grid-gap" => {
            let first = lower.split_whitespace().last().unwrap_or("");
            st.gap = length(first, base).map(|x| x.clamp(0, 200) as i16).unwrap_or(0);
        }
        "justify-content" => {
            st.justify = match lower.as_str() {
                "center" => 1,
                "flex-end" | "end" | "right" => 2,
                "space-between" => 3,
                "space-around" | "space-evenly" => 4,
                _ => 0,
            };
        }
        "grid-template-columns" => {
            st.tracks.clear();
            st.auto_min = 0;
            let mut rest = lower.as_str();
            while !rest.trim().is_empty() {
                rest = rest.trim_start();
                if let Some(r) = rest.strip_prefix("repeat(") {
                    let mut depth = 1;
                    let mut end = r.len();
                    for (i, ch) in r.char_indices() {
                        match ch {
                            '(' => depth += 1,
                            ')' => {
                                depth -= 1;
                                if depth == 0 {
                                    end = i;
                                    break;
                                }
                            }
                            _ => {}
                        }
                    }
                    let inner = &r[..end];
                    rest = r.get(end + 1..).unwrap_or("");
                    let (cnt, what) = inner.split_once(',').unwrap_or((inner, "1fr"));
                    let one = track(what.trim(), base);
                    if cnt.trim().starts_with("auto") {
                        let mn = what.find("minmax(").map(|i| &what[i + 7..]).and_then(|m| m.split(',').next()).and_then(|m| length(m.trim(), base)).unwrap_or(200);
                        st.auto_min = mn.clamp(40, 2000) as u16;
                        st.tracks.push(Track::Fr(1));
                    } else if let (Ok(n), Some(t)) = (cnt.trim().parse::<usize>(), one) {
                        for _ in 0..n.min(12) {
                            st.tracks.push(t);
                        }
                    }
                } else {
                    let tok_end = rest.find(|c: char| c.is_whitespace()).unwrap_or(rest.len());
                    let tok = &rest[..tok_end];
                    rest = &rest[tok_end..];
                    if let Some(t) = track(tok, base) {
                        if st.tracks.len() < 12 {
                            st.tracks.push(t);
                        }
                    }
                }
            }
        }
        "width" => {
            let t = lower.trim();
            if let Some(p) = t.strip_suffix('%') {
                st.width = p.trim().parse::<f32>().ok().map(|v| (v.clamp(0.0, 100.0) as u16, true));
            } else {
                st.width = length(t, base).map(|x| (x.clamp(0, 4000) as u16, false));
            }
        }
        "border" | "border-top" | "border-bottom" | "border-left" | "border-right" => {
            let first = lower.split_whitespace().next().unwrap_or("");
            st.border = !(lower == "none" || lower == "0" || first == "0" || first == "0px" || lower.contains("none") || lower.contains("hidden"));
        }
        "border-collapse" | "border-spacing" => {}
        "visibility" => {
            if lower == "hidden" {
                st.hidden = true;
            }
        }
        "margin-top" => st.mt = length(&lower, base).map(|x| x.clamp(0, 200) as i16),
        "margin-bottom" => st.mb = length(&lower, base).map(|x| x.clamp(0, 200) as i16),
        "margin-left" | "padding-left" => st.ml = length(&lower, base).map(|x| x.clamp(0, 300) as i16),
        "margin" => {
            let m = margin_values(&lower, base);
            let get = |i: usize| m.get(i).copied().flatten().map(|x| x.clamp(0, 200) as i16);
            match m.len() {
                1 => {
                    st.mt = get(0);
                    st.mb = get(0);
                }
                2 | 3 => {
                    st.mt = get(0);
                    st.mb = if m.len() == 3 { get(2) } else { get(0) };
                }
                4 => {
                    st.mt = get(0);
                    st.mb = get(2);
                    st.ml = get(3);
                }
                _ => {}
            }
        }
        _ => {}
    }
}

pub fn luminance(c: u32) -> i32 {
    let (r, g, b) = ((c >> 16) & 255, (c >> 8) & 255, c & 255);
    ((r * 299 + g * 587 + b * 114) / 1000) as i32
}

pub fn readable(fg: u32, bg: u32) -> bool {
    (luminance(fg) - luminance(bg)).abs() >= 90
}
