use kernel::drivers::keyboard::{Key, KeyEvent};
use kernel::fs;
use gfx::{icons, Canvas};
use wm::app::{Action, App, AppKind, MouseEv, MouseKind};
use wm::widgets::{button, hit, selection};
use wm::{col, request};
use alloc::string::{String, ToString};
use alloc::vec::Vec;

const TOOL_H: i32 = 46;
const SIDE_W: i32 = 150;
const ROW_H: i32 = 32;
const STATUS_H: i32 = 28;

pub struct Files {
    path: String,
    items: Vec<(String, bool, usize)>,
    sel: Option<usize>,
    scroll: usize,
    mx: i32,
    my: i32,
    last_click: (u64, usize),
    now: u64,
    status: String,
    w: i32,
}

fn toolbar(w: i32) -> [(i32, i32, &'static str); 3] {
    let compact = w < 700;
    let (wd, wf, wl) = if compact { (62, 56, 60) } else { (106, 90, 86) };
    let (ld, lf, ll) = if compact { ("+ Dir", "+ File", "Delete") } else { ("New Folder", "New File", "Delete") };
    let xl = w - 12 - wl;
    let xf = xl - 8 - wf;
    let xd = xf - 8 - wd;
    [(xd, wd, ld), (xf, wf, lf), (xl, wl, ll)]
}

impl Files {
    pub fn new(path: Option<String>) -> Files {
        let p = path.filter(|p| fs::fs().is_dir(p)).unwrap_or_else(|| "/home/guest".to_string());
        let mut f = Files { path: p, items: Vec::new(), sel: None, scroll: 0, mx: -1, my: -1, last_click: (0, usize::MAX), now: 0, status: String::new(), w: 620 };
        f.refresh();
        f
    }

    fn refresh(&mut self) {
        self.items = fs::fs().list(&self.path);
        self.sel = None;
        self.scroll = 0;
    }
    fn go(&mut self, p: &str) {
        self.path = p.to_string();
        self.status.clear();
        self.refresh();
    }
    fn child(&self, name: &str) -> String {
        if self.path == "/" { alloc::format!("/{}", name) } else { alloc::format!("{}/{}", self.path, name) }
    }
    fn open_sel(&mut self, i: usize) {
        let (name, is_dir, size) = self.items[i].clone();
        let p = self.child(&name);
        if is_dir {
            self.go(&p);
        } else {
            request(Action::Open(if size > 64 * 1024 { AppKind::Viewer } else { AppKind::Notes }, Some(p)));
        }
    }
    fn delete_sel(&mut self) {
        if let Some(i) = self.sel {
            let p = self.child(&self.items[i].0);
            self.status = match fs::fs().remove(&p) {
                Ok(()) => alloc::format!("Deleted {}", self.items[i].0),
                Err(e) => e.to_string(),
            };
            let keep = self.scroll;
            let msg = core::mem::take(&mut self.status);
            self.refresh();
            self.status = msg;
            self.scroll = keep.min(self.items.len().saturating_sub(1));
        }
    }
    fn visible_rows(&self, h: i32) -> usize {
        (((h - TOOL_H - STATUS_H - 26) / ROW_H) as usize).max(1)
    }
}

impl App for Files {
    fn title(&self) -> String {
        alloc::format!("Files - {}", self.path)
    }
    fn min_size(&self) -> (i32, i32) {
        (480, 280)
    }
    fn tick(&mut self, now: u64) -> bool {
        self.now = now;
        false
    }

    fn key(&mut self, e: KeyEvent) {
        let n = self.items.len();
        match e.key {
            Key::Down if n > 0 => self.sel = Some(self.sel.map(|s| (s + 1).min(n - 1)).unwrap_or(0)),
            Key::Up if n > 0 => self.sel = Some(self.sel.map(|s| s.saturating_sub(1)).unwrap_or(0)),
            Key::Enter => {
                if let Some(i) = self.sel {
                    self.open_sel(i);
                }
            }
            Key::Backspace => {
                let p = fs::parent(&self.path);
                self.go(&p);
            }
            Key::Delete => self.delete_sel(),
            _ => {}
        }
    }

    fn mouse(&mut self, e: MouseEv) {
        self.mx = e.x;
        self.my = e.y;
        match e.kind {
            MouseKind::Wheel(d) => {
                let max = self.items.len().saturating_sub(1) as i32;
                self.scroll = (self.scroll as i32 - d * 2).clamp(0, max) as usize;
            }
            MouseKind::Down(1) => {
                let w = self.w;
                if hit(e.x, e.y, SIDE_W + 10, 9, 30, 28) {
                    let p = fs::parent(&self.path);
                    return self.go(&p);
                }
                let tb = toolbar(w);
                if hit(e.x, e.y, tb[2].0, 9, tb[2].1, 28) {
                    return self.delete_sel();
                }
                if hit(e.x, e.y, tb[1].0, 9, tb[1].1, 28) {
                    let n = fs::fs().unique_name(&self.path, "untitled", ".txt");
                    let p = self.child(&n);
                    let _ = fs::fs().write(&p, b"");
                    self.refresh();
                    self.sel = self.items.iter().position(|i| i.0 == n);
                    return;
                }
                if hit(e.x, e.y, tb[0].0, 9, tb[0].1, 28) {
                    let n = fs::fs().unique_name(&self.path, "folder", "");
                    let p = self.child(&n);
                    let _ = fs::fs().mkdir(&p);
                    self.refresh();
                    self.sel = self.items.iter().position(|i| i.0 == n);
                    return;
                }
                if e.x < SIDE_W && e.y > TOOL_H {
                    let places = ["/home/guest", "/docs", "/etc", "/mnt", "/"];
                    let i = (e.y - TOOL_H - 34) / 34;
                    if e.y >= TOOL_H + 34 && (i as usize) < places.len() {
                        self.go(places[i as usize]);
                    }
                    return;
                }
                if e.x >= SIDE_W && e.y >= TOOL_H + 26 {
                    let row = ((e.y - TOOL_H - 26) / ROW_H) as usize + self.scroll;
                    if row < self.items.len() {
                        self.sel = Some(row);
                        if self.last_click.1 == row && self.now - self.last_click.0 < 400 {
                            self.open_sel(row);
                            self.last_click = (0, usize::MAX);
                        } else {
                            self.last_click = (self.now, row);
                        }
                    } else {
                        self.sel = None;
                    }
                }
            }
            _ => {}
        }
    }

    fn draw(&mut self, c: &Canvas, focused: bool) {
        self.w = c.w;
        c.fill(col::win());
        c.fill_rect(0, 0, c.w, TOOL_H, col::panel());
        c.hspan(0, TOOL_H - 1, c.w, col::fg(), 24);
        button(c, SIDE_W + 10, 9, 30, 28, "<", hit(self.mx, self.my, SIDE_W + 10, 9, 30, 28), false);
        let tb = toolbar(c.w);
        let pw = tb[0].0 - 8 - (SIDE_W + 48);
        if pw > 40 {
            c.fill_round(SIDE_W + 48, 9, pw, 28, 6, col::win(), 255);
            c.ring_round(SIDE_W + 48, 9, pw, 28, 6, col::fg(), 30);
            let mut shown = self.path.clone();
            while gfx::text_width(&shown) > pw - 20 && shown.len() > 4 {
                shown.remove(0);
            }
            c.text_center_y(SIDE_W + 58, 9, 28, &shown, col::fg());
        }
        for (i, (bx, bw, bl)) in tb.iter().enumerate() {
            button(c, *bx, 9, *bw, 28, bl, hit(self.mx, self.my, *bx, 9, *bw, 28), false && i == 0);
        }

        c.fill_rect(0, TOOL_H, SIDE_W, c.h - TOOL_H, col::win_alt());
        c.vline(SIDE_W - 1, TOOL_H, c.h - TOOL_H, col::fg(), 18);
        c.text_small(18, TOOL_H + 12, "PLACES", col::faint());
        let places = [("Home", "/home/guest"), ("Documents", "/docs"), ("Config", "/etc"), ("Disks", "/mnt"), ("Root", "/")];
        for (i, (n, p)) in places.iter().enumerate() {
            let y = TOOL_H + 34 + i as i32 * 34;
            let active = self.path == *p;
            let hv = hit(self.mx, self.my, 0, y, SIDE_W, 32);
            if active || hv {
                c.fill_round(8, y, SIDE_W - 16, 30, 7, col::accent(), if active { 255 } else { 36 });
            }
            c.text_center_y(20, y, 30, n, if active { col::on_accent() } else { col::fg() });
        }

        let (lx, lw) = (SIDE_W, c.w - SIDE_W);
        c.text_small(lx + 52, TOOL_H + 9, "NAME", col::faint());
        c.text_small(c.w - 80, TOOL_H + 9, "SIZE", col::faint());
        let rows = self.visible_rows(c.h);
        let list = c.clipped(lx, TOOL_H + 26, lw, c.h - TOOL_H - STATUS_H - 26);
        for r in 0..rows {
            let i = self.scroll + r;
            if i >= self.items.len() {
                break;
            }
            let y = TOOL_H + 26 + r as i32 * ROW_H;
            let (name, is_dir, size) = &self.items[i];
            let selected = self.sel == Some(i);
            let hv = hit(self.mx, self.my, lx, y, lw, ROW_H);
            if selected {
                selection(&list, lx + 8, y, lw - 16, ROW_H - 2, focused);
            } else if hv {
                selection(&list, lx + 8, y, lw - 16, ROW_H - 2, false);
            }
            let bgc = col::win();
            if *is_dir {
                icons::folder_small(c, lx + 20, y + 7, gui_folder());
            } else {
                icons::file_small(c, lx + 21, y + 7, col::dim(), bgc);
            }
            c.text_center_y(lx + 52, y, ROW_H - 2, name, col::fg());
            if !*is_dir {
                let s = if *size < 1024 { alloc::format!("{} B", size) } else { alloc::format!("{} KB", size / 1024) };
                c.text_center_y(c.w - 16 - gfx::text_width(&s), y, ROW_H - 2, &s, col::dim());
            }
        }
        if self.items.is_empty() {
            c.text(lx + 52, TOOL_H + 46, "This folder is empty", col::dim());
        }
        wm::widgets::scrollbar(c, c.w - 9, TOOL_H + 30, c.h - TOOL_H - STATUS_H - 36, self.items.len() as i32, rows as i32, self.scroll as i32);

        let sy = c.h - STATUS_H;
        c.fill_rect(SIDE_W, sy, c.w - SIDE_W, STATUS_H, col::panel());
        c.hspan(SIDE_W, sy, c.w - SIDE_W, col::fg(), 24);
        let msg = if self.status.is_empty() { alloc::format!("{} items", self.items.len()) } else { self.status.clone() };
        c.text_center_y(SIDE_W + 14, sy, STATUS_H, &msg, col::dim());
        let st = if kernel::drivers::ata::sectors() > 0 { if fs::fs().dirty { "saving..." } else { "saved to disk" } } else { "RAM only" };
        c.text_center_y(c.w - gfx::text_width(st) - 14, sy, STATUS_H, st, col::dim());
    }
}

fn gui_folder() -> u32 {
    wm::app::AppKind::Files.color()
}
