use kernel::drivers::keyboard::{Key, KeyEvent};
use kernel::fs;
use gfx::{font, Canvas};
use wm::app::{App, MouseEv, MouseKind};
use wm::col;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

pub const R_FG: u8 = 0;
pub const R_DIM: u8 = 1;
pub const R_FAINT: u8 = 2;
pub const R_ACC: u8 = 3;
pub const R_GOOD: u8 = 4;
pub const R_BAD: u8 = 5;

#[derive(Clone, Copy)]
pub struct Cell {
    pub ch: u8,
    pub role: u8,
}

pub struct Terminal {
    lines: Vec<Vec<Cell>>,
    pub input: String,
    cursor: usize,
    history: Vec<String>,
    hist_pos: usize,
    pub cwd: String,
    scroll: usize,
    blink_on: bool,
    last_blink: u64,
    pub close: bool,
    pub capture: Option<String>,
    pub role: u8,
    pub cols: usize,
    pending: Option<String>,
    pub job: Option<net::Job>,
    pub proc: Option<u32>,
}

pub const MAX_LINES: usize = 1500;

impl Terminal {
    pub fn new() -> Terminal {
        let mut t = Terminal {
            lines: alloc::vec![Vec::new()],
            input: String::new(),
            cursor: 0,
            history: Vec::new(),
            hist_pos: 0,
            cwd: "/home/guest".to_string(),
            scroll: 0,
            blink_on: true,
            last_blink: 0,
            close: false,
            capture: None,
            role: R_FG,
            cols: 80,
            pending: None,
            job: None,
            proc: None,
        };
        t.print_c(&alloc::format!("zOS {}", kernel::VERSION), R_FG);
        t.print_c("  -  type ", R_DIM);
        t.print_c("help", R_FG);
        t.print_c(" for commands\n\n", R_DIM);
        t
    }

    pub fn with_startup(cmd: Option<String>) -> Terminal {
        let mut t = Terminal::new();
        t.pending = cmd;
        t
    }

    pub fn clear(&mut self) {
        self.lines.clear();
        self.lines.push(Vec::new());
        self.scroll = 0;
    }

    pub fn print(&mut self, s: &str) {
        let r = self.role;
        self.print_c(s, r);
    }
    pub fn println(&mut self, s: &str) {
        self.print(s);
        self.print("\n");
    }
    pub fn print_c(&mut self, s: &str, role: u8) {
        if let Some(cap) = self.capture.as_mut() {
            cap.push_str(s);
            return;
        }
        for b in s.bytes() {
            match b {
                b'\n' => {
                    self.lines.push(Vec::new());
                    if self.lines.len() > MAX_LINES {
                        self.lines.remove(0);
                    }
                }
                b'\t' => {
                    for _ in 0..4 {
                        self.lines.last_mut().unwrap().push(Cell { ch: b' ', role });
                    }
                }
                b'\r' => {}
                b => self.lines.last_mut().unwrap().push(Cell { ch: b, role }),
            }
        }
    }

    fn prompt(&self) -> Vec<Cell> {
        let mut v = Vec::new();
        let mut add = |s: &str, r: u8| {
            for b in s.bytes() {
                v.push(Cell { ch: b, role: r });
            }
        };
        add(&alloc::format!("guest@{}", fs::hostname()), R_ACC);
        add(" ", R_DIM);
        let shown = if self.cwd.starts_with("/home/guest") { alloc::format!("~{}", &self.cwd[11..]) } else { self.cwd.clone() };
        add(&shown, R_DIM);
        add(" > ", R_FG);
        v
    }

    fn submit(&mut self) {
        let line = core::mem::take(&mut self.input);
        self.cursor = 0;
        let mut cells = self.prompt();
        cells.extend(line.bytes().map(|b| Cell { ch: b, role: R_FG }));
        self.lines.last_mut().unwrap().extend(cells);
        self.lines.push(Vec::new());
        if !line.trim().is_empty() {
            if self.history.last() != Some(&line) {
                self.history.push(line.clone());
            }
            crate::shell::exec(self, &line);
        }
        self.hist_pos = self.history.len();
        self.scroll = 0;
    }

    fn complete(&mut self) {
        let before: String = self.input.chars().take(self.cursor).collect();
        let words: Vec<&str> = before.split(' ').collect();
        let last = words.last().copied().unwrap_or("");
        let mut matches: Vec<String> = Vec::new();
        if words.len() <= 1 {
            for c in crate::shell::COMMANDS {
                if c.starts_with(last) {
                    matches.push(c.to_string());
                }
            }
        } else {
            let (dir_part, name_part) = match last.rfind('/') {
                Some(i) => (&last[..=i], &last[i + 1..]),
                None => ("", last),
            };
            let dir = fs::resolve(&self.cwd, if dir_part.is_empty() { "." } else { dir_part });
            for (n, is_dir, _) in fs::fs().list(&dir) {
                if n.starts_with(name_part) {
                    matches.push(alloc::format!("{}{}{}", dir_part, n, if is_dir { "/" } else { "" }));
                }
            }
        }
        if matches.len() == 1 {
            let m = matches.remove(0);
            let keep = before.len() - last.len();
            let mut new = before[..keep].to_string();
            new.push_str(&m);
            if !m.ends_with('/') {
                new.push(' ');
            }
            let rest: String = self.input.chars().skip(self.cursor).collect();
            self.cursor = new.chars().count();
            new.push_str(&rest);
            self.input = new;
        } else if matches.len() > 1 {
            let mut l = self.prompt();
            l.extend(self.input.bytes().map(|b| Cell { ch: b, role: R_FG }));
            self.lines.last_mut().unwrap().extend(l);
            self.lines.push(Vec::new());
            self.print_c(&matches.join("  "), R_DIM);
            self.print("\n");
        }
    }
}

fn role_color(r: u8) -> u32 {
    match r {
        R_DIM => col::dim(),
        R_FAINT => col::faint(),
        R_ACC => col::accent(),
        R_GOOD => col::good(),
        R_BAD => col::danger(),
        _ => col::fg(),
    }
}

impl App for Terminal {
    fn title(&self) -> String {
        alloc::format!("Terminal - {}", self.cwd)
    }
    fn min_size(&self) -> (i32, i32) {
        (320, 180)
    }
    fn wants_close(&self) -> bool {
        self.close
    }
    fn tick(&mut self, now: u64) -> bool {
        if let Some(j) = self.job.clone() {
            let mut lines = alloc::vec::Vec::new();
            let done = {
                let mut s = j.borrow_mut();
                while let Some(l) = s.out.pop_front() {
                    lines.push(l);
                }
                s.done
            };
            let any = !lines.is_empty() || done;
            for (role, s) in lines {
                self.print_c(&s, role);
                self.print_c("\n", role);
            }
            if done {
                self.job = None;
            }
            if any {
                self.scroll = 0;
                return true;
            }
        }
        if let Some(pid) = self.proc {
            let out = kernel::proc::take_output(pid);
            let mut any = false;
            if !out.is_empty() {
                let text = String::from_utf8_lossy(&out).into_owned();
                self.print_c(&text, R_FG);
                any = true;
            }
            match kernel::proc::exit_code(pid) {
                Some(Some(code)) => {
                    let rest = kernel::proc::take_output(pid);
                    if !rest.is_empty() {
                        let text = String::from_utf8_lossy(&rest).into_owned();
                        self.print_c(&text, R_FG);
                    }
                    if self.lines.last().map(|l| !l.is_empty()).unwrap_or(false) {
                        self.print_c("\n", R_FG);
                    }
                    if code != 0 {
                        let msg = if code > 128 && code < 160 {
                            alloc::format!("[process {} killed by signal {}]\n", pid, code - 128)
                        } else {
                            alloc::format!("[process {} exited with status {}]\n", pid, code)
                        };
                        self.print_c(&msg, R_DIM);
                    }
                    kernel::proc::terminate_group(pid);
                    self.proc = None;
                    self.input.clear();
                    self.cursor = 0;
                    any = true;
                }
                None => {
                    self.proc = None;
                    any = true;
                }
                _ => {}
            }
            if any {
                self.scroll = 0;
                return true;
            }
        }
        if now - self.last_blink >= 530 {
            self.last_blink = now;
            self.blink_on = !self.blink_on;
            return true;
        }
        false
    }

    fn mouse(&mut self, e: MouseEv) {
        if let MouseKind::Wheel(d) = e.kind {
            if d < 0 {
                self.scroll += (-d as usize) * 3;
            } else {
                self.scroll = self.scroll.saturating_sub(d as usize * 3);
            }
        }
    }

    fn key(&mut self, e: KeyEvent) {
        self.blink_on = true;
        if let Some(pid) = self.proc {
            match e.key {
                Key::Char(c) if e.ctrl => match c {
                    'c' => {
                        kernel::proc::interrupt(pid);
                        self.print_c("^C\n", R_DIM);
                    }
                    'd' => kernel::proc::close_input(pid),
                    _ => {}
                },
                Key::Char(c) => {
                    self.input.push(c);
                    self.cursor = self.input.chars().count();
                }
                Key::Backspace => {
                    self.input.pop();
                    self.cursor = self.input.chars().count();
                }
                Key::Enter => {
                    let line = core::mem::take(&mut self.input);
                    self.cursor = 0;
                    self.print_c(&line, R_FG);
                    self.print_c("\n", R_FG);
                    kernel::proc::send_input(pid, line.as_bytes());
                    kernel::proc::send_input(pid, b"\n");
                }
                _ => {}
            }
            return;
        }
        if let Some(j) = self.job.clone() {
            if e.ctrl && e.key == Key::Char('c') {
                self.job = None;
                j.borrow_mut().cancelled = true;
                self.input.clear();
                self.cursor = 0;
                self.print_c("^C\n", R_DIM);
            } else if j.borrow().wants_input {
                match e.key {
                    Key::Char(c) if !e.ctrl => {
                        self.input.push(c);
                        self.cursor = self.input.chars().count();
                    }
                    Key::Backspace => {
                        self.input.pop();
                        self.cursor = self.input.chars().count();
                    }
                    Key::Enter => {
                        let line = core::mem::take(&mut self.input);
                        self.cursor = 0;
                        if !line.is_empty() {
                            j.borrow_mut().input.push_back(line);
                        }
                    }
                    _ => {}
                }
            }
            return;
        }
        match e.key {
            Key::Char(c) if e.ctrl => match c {
                'l' => self.clear(),
                'c' => {
                    let mut l = self.prompt();
                    l.extend(self.input.bytes().map(|b| Cell { ch: b, role: R_FG }));
                    l.extend(b"^C".iter().map(|&b| Cell { ch: b, role: R_DIM }));
                    self.lines.last_mut().unwrap().extend(l);
                    self.lines.push(Vec::new());
                    self.input.clear();
                    self.cursor = 0;
                }
                'u' => {
                    self.input = self.input.chars().skip(self.cursor).collect();
                    self.cursor = 0;
                }
                'a' => self.cursor = 0,
                'e' => self.cursor = self.input.chars().count(),
                _ => {}
            },
            Key::Char(c) => {
                let idx = self.input.char_indices().nth(self.cursor).map(|(i, _)| i).unwrap_or(self.input.len());
                self.input.insert(idx, c);
                self.cursor += 1;
                self.scroll = 0;
            }
            Key::Enter => self.submit(),
            Key::Backspace => {
                if self.cursor > 0 {
                    let idx = self.input.char_indices().nth(self.cursor - 1).map(|(i, _)| i).unwrap();
                    self.input.remove(idx);
                    self.cursor -= 1;
                }
            }
            Key::Delete => {
                if let Some((idx, _)) = self.input.char_indices().nth(self.cursor) {
                    self.input.remove(idx);
                }
            }
            Key::Left => self.cursor = self.cursor.saturating_sub(1),
            Key::Right => self.cursor = (self.cursor + 1).min(self.input.chars().count()),
            Key::Home => self.cursor = 0,
            Key::End => self.cursor = self.input.chars().count(),
            Key::Up => {
                if self.hist_pos > 0 {
                    self.hist_pos -= 1;
                    self.input = self.history[self.hist_pos].clone();
                    self.cursor = self.input.chars().count();
                }
            }
            Key::Down => {
                if self.hist_pos + 1 < self.history.len() {
                    self.hist_pos += 1;
                    self.input = self.history[self.hist_pos].clone();
                } else {
                    self.hist_pos = self.history.len();
                    self.input.clear();
                }
                self.cursor = self.input.chars().count();
            }
            Key::PageUp => self.scroll += 10,
            Key::PageDown => self.scroll = self.scroll.saturating_sub(10),
            Key::Tab => self.complete(),
            _ => {}
        }
    }

    fn draw(&mut self, c: &Canvas, focused: bool) {
        c.fill(col::win());
        let (padx, pady) = (16, 10);
        let cols = (((c.w - padx * 2) / font::CW) as usize).max(10);
        let rows = (((c.h - pady * 2) / font::CH) as usize).max(1);
        self.cols = cols;
        if let Some(cmd) = self.pending.take() {
            let mut cells = self.prompt();
            cells.extend(cmd.bytes().map(|b| Cell { ch: b, role: R_FG }));
            self.lines.last_mut().unwrap().extend(cells);
            self.lines.push(Vec::new());
            crate::shell::exec(self, &cmd);
        }

        let typing = self.job.as_ref().map(|j| j.borrow().wants_input).unwrap_or(false);
        let mut live = if typing {
            alloc::vec![Cell { ch: b'>', role: R_ACC }, Cell { ch: b' ', role: R_DIM }]
        } else if self.job.is_some() || self.proc.is_some() {
            Vec::new()
        } else {
            self.prompt()
        };
        let prompt_len = live.len();
        if self.job.is_none() || typing {
            live.extend(self.input.bytes().map(|b| Cell { ch: b, role: R_FG }));
        }
        let live_idx = self.lines.len() - 1;
        let mut live_full: Vec<Cell> = self.lines[live_idx].clone();
        let pre = live_full.len();
        live_full.extend(live);

        let need = rows + self.scroll + 1;
        let mut vrows: Vec<(Vec<Cell>, Option<usize>)> = Vec::new();
        let cursor_abs = pre + prompt_len + self.cursor;
        let mut li = live_idx as isize;
        while li >= 0 && vrows.len() < need {
            let line: &Vec<Cell> = if li as usize == live_idx { &live_full } else { &self.lines[li as usize] };
            let n_chunks = ((line.len() + cols) / cols).max(1);
            for k in (0..n_chunks).rev() {
                let s = k * cols;
                let e = (s + cols).min(line.len());
                let chunk = if s <= e { line[s..e].to_vec() } else { Vec::new() };
                let cur = if li as usize == live_idx && cursor_abs >= s && cursor_abs < s + cols { Some(cursor_abs - s) } else { None };
                vrows.push((chunk, cur));
            }
            li -= 1;
        }
        let scroll = self.scroll.min(vrows.len().saturating_sub(1));
        self.scroll = scroll;
        for r in 0..rows {
            let idx = r + scroll;
            if idx >= vrows.len() {
                break;
            }
            let y = if vrows.len() < rows { pady + (vrows.len() - 1 - r) as i32 * font::CH } else { c.h - pady - font::CH - r as i32 * font::CH };
            let (cells, cur) = &vrows[idx];
            let mut i = 0;
            while i < cells.len() {
                let role = cells[i].role;
                let mut j = i;
                let mut run = String::new();
                while j < cells.len() && cells[j].role == role {
                    run.push(cells[j].ch as char);
                    j += 1;
                }
                c.text_mono(padx + i as i32 * font::CW, y, &run, role_color(role));
                i = j;
            }
            if let Some(cc) = cur {
                let x = padx + *cc as i32 * font::CW;
                if focused && self.blink_on {
                    c.fill_rect(x, y + 1, font::CW, font::CH - 2, col::fg());
                    if let Some(cell) = cells.get(*cc) {
                        let s = [cell.ch];
                        c.text_mono(x, y, core::str::from_utf8(&s).unwrap_or("?"), col::inv());
                    }
                } else if !focused {
                    c.rect_outline(x, y + 1, font::CW, font::CH - 2, col::fg(), 140);
                }
            }
        }
        if scroll > 0 {
            let msg = alloc::format!("scrolled +{}", scroll);
            let w = gfx::text_width(&msg) + 20;
            c.fill_round(c.w - w - 14, 10, w, 24, 12, col::raised(), 255);
            c.text_center_y(c.w - w - 4, 10, 24, &msg, col::dim());
        }
    }
}
