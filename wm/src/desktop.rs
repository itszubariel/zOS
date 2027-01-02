use super::app::*;
use super::launcher::{self, Launcher};
use super::{col, take_actions, PANEL_H, TITLE_H};
use kernel::drivers::{keyboard, mouse, pit, rtc};
use gfx::{self, icons, icons::Icon, Canvas, Rect};
use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicU32, Ordering};

pub static CPU_PCT: AtomicU32 = AtomicU32::new(0);
pub static FPS: AtomicU32 = AtomicU32::new(0);

const ANIM_MS: u64 = 170;
const GEO_MS: u64 = 210;
const DESK_MS: u64 = 240;
pub const FADE_MS: u64 = 150;

pub fn ease(now: u64, t0: u64, dur: u64) -> i32 {
    let p = (now.saturating_sub(t0) * 256 / dur).min(256) as i32;
    let q = 256 - p;
    256 - q * q / 256 * q / 256
}
fn lerp_i(a: i32, b: i32, e: i32) -> i32 {
    a + (b - a) * e / 256
}
fn lerp_rect(a: Rect, b: Rect, e: i32) -> Rect {
    Rect::new(lerp_i(a.x, b.x, e), lerp_i(a.y, b.y, e), lerp_i(a.w, b.w, e).max(1), lerp_i(a.h, b.h, e).max(1))
}
fn scale_rect(r: Rect, k: i32) -> Rect {
    let (w, h) = (r.w * k / 256, r.h * k / 256);
    Rect::new(r.x + (r.w - w) / 2, r.y + (r.h - h) / 2, w.max(1), h.max(1))
}

const DESKTOPS: u8 = 4;
const RADIUS: i32 = 9;

#[derive(Clone, Copy, PartialEq)]
enum WinState {
    Opening(u64),
    Normal,
    Closing(u64),
    Minimizing(u64),
    Restoring(u64),
}

struct Window {
    id: u32,
    kind: AppKind,
    r: Rect,
    saved: Option<Rect>,
    tiled: bool,
    minimized: bool,
    desk: u8,
    state: WinState,
    app: Box<dyn App>,
    surf: Vec<u32>,
    anim: Option<(Rect, u64)>,
}

#[derive(Clone, Copy, PartialEq)]
enum Snap {
    Left,
    Right,
    Max,
}

#[derive(Clone, Copy)]
enum Drag {
    None,
    Move { id: u32, ox: i32, oy: i32 },
    Resize { id: u32, rx: bool, ry: bool, sx: i32, sy: i32, sw: i32, sh: i32 },
}

#[derive(Clone, Copy, PartialEq)]
enum PItem {
    Launcher,
    Pager(u8),
    Task(u32),
    Mode,
    ShowDesktop,
}

pub struct Desktop {
    w: i32,
    h: i32,
    windows: Vec<Window>,
    next_id: u32,
    mx: i32,
    my: i32,
    buttons: u8,
    drag: Drag,
    capture: Option<u32>,
    launcher: Launcher,
    cur: u8,
    snap: Option<Snap>,
    last_click: (u64, u32),
    dirty: bool,
    time: rtc::DateTime,
    last_time_poll: u64,
    last_sync: u64,
    pub now: u64,
    slide: Option<(u8, u64)>,
    snap_t: u64,
    wall: Vec<u32>,
    wall_dark: bool,
    help: bool,
    help_t: u64,
    fade: Option<(Vec<u32>, u64)>,
}

pub fn app_for(kind: AppKind, arg: Option<String>) -> Box<dyn App> {
    crate::make_app(kind, arg)
}

impl Desktop {
    pub fn new() -> Desktop {
        let (w, h) = gfx::size();
        Desktop {
            w,
            h,
            windows: Vec::new(),
            next_id: 1,
            mx: w / 2,
            my: h / 2,
            buttons: 0,
            drag: Drag::None,
            capture: None,
            launcher: Launcher::new(),
            cur: 0,
            snap: None,
            last_click: (0, 0),
            dirty: true,
            time: rtc::now(),
            last_time_poll: 0,
            last_sync: 0,
            now: 0,
            slide: None,
            snap_t: 0,
            wall: Vec::new(),
            wall_dark: true,
            help: false,
            help_t: 0,
            fade: None,
        }
    }

    fn work_h(&self) -> i32 {
        self.h - PANEL_H
    }

    pub fn open(&mut self, kind: AppKind, arg: Option<String>) {
        let n = self.windows.iter().filter(|w| w.desk == self.cur).count() as i32;
        let (w, h) = self.scaled_size(kind);
        let x = (60 + (n % 6) * 32).min(self.w - w - 8).max(0);
        let y = (30 + (n % 6) * 28).min(self.work_h() - h - 8).max(0);
        self.open_at(kind, arg, x, y);
    }

    fn scaled_size(&self, kind: AppKind) -> (i32, i32) {
        let (dw, dh) = kind.default_size();
        let k = (self.w.max(1280)) * 100 / 1280;
        ((dw * k / 100).min(self.w - 16), (dh * k / 100).min(self.work_h() - 16))
    }

    pub fn open_at(&mut self, kind: AppKind, arg: Option<String>, x: i32, y: i32) {
        let (w, h) = self.scaled_size(kind);
        let x = x.min(self.w - w).max(0);
        let y = y.min(self.work_h() - h).max(0);
        self.open_rect(kind, arg, Rect::new(x, y, w, h));
    }

    pub fn open_rect(&mut self, kind: AppKind, arg: Option<String>, r: Rect) {
        let app = app_for(kind, arg);
        let (mw, mh) = app.min_size();
        let w = r.w.max(mw).min(self.w);
        let h = r.h.max(mh + TITLE_H).min(self.work_h());
        let x = r.x.min(self.w - w).max(0);
        let y = r.y.min(self.work_h() - h).max(0);
        let id = self.next_id;
        self.next_id += 1;
        self.windows.push(Window {
            id,
            kind,
            r: Rect::new(x, y, w, h),
            saved: None,
            tiled: false,
            minimized: false,
            desk: self.cur,
            state: WinState::Opening(self.now),
            app,
            surf: Vec::new(),
            anim: None,
        });
        self.dirty = true;
    }

    pub fn screen_size(&self) -> (i32, i32) {
        (self.w, self.work_h())
    }

    fn idx(&self, id: u32) -> Option<usize> {
        self.windows.iter().position(|w| w.id == id)
    }
    fn on_screen(&self, w: &Window) -> bool {
        w.desk == self.cur && !w.minimized
    }
    fn active(&self, w: &Window) -> bool {
        self.on_screen(w) && !matches!(w.state, WinState::Closing(_) | WinState::Minimizing(_))
    }
    fn focused_idx(&self) -> Option<usize> {
        (0..self.windows.len()).rev().find(|&i| self.active(&self.windows[i]))
    }
    fn raise(&mut self, id: u32) {
        if let Some(i) = self.idx(id) {
            if i != self.windows.len() - 1 {
                let w = self.windows.remove(i);
                self.windows.push(w);
            }
        }
        self.dirty = true;
    }
    fn restore(&mut self, id: u32) {
        let now = self.now;
        let cur = self.cur;
        if let Some(i) = self.idx(id) {
            let w = &mut self.windows[i];
            w.desk = cur;
            if w.minimized {
                w.minimized = false;
                w.state = WinState::Restoring(now);
            }
        }
        self.raise(id);
    }
    fn close(&mut self, id: u32) {
        if let Some(i) = self.idx(id) {
            self.windows[i].state = WinState::Closing(self.now);
            self.dirty = true;
        }
    }
    fn minimize(&mut self, id: u32) {
        if let Some(i) = self.idx(id) {
            self.windows[i].state = WinState::Minimizing(self.now);
            self.dirty = true;
        }
    }
    fn set_geometry(&mut self, id: u32, snap: Snap) {
        let (sw, wh) = (self.w, self.work_h());
        if let Some(i) = self.idx(id) {
            let w = &mut self.windows[i];
            if !w.tiled {
                w.saved = Some(w.r);
            }
            w.anim = Some((w.r, self.now));
            w.r = match snap {
                Snap::Left => Rect::new(0, 0, sw / 2, wh),
                Snap::Right => Rect::new(sw / 2, 0, sw - sw / 2, wh),
                Snap::Max => Rect::new(0, 0, sw, wh),
            };
            w.tiled = true;
            self.dirty = true;
        }
    }
    fn toggle_max(&mut self, id: u32) {
        if let Some(i) = self.idx(id) {
            if self.windows[i].tiled {
                let w = &mut self.windows[i];
                if let Some(s) = w.saved.take() {
                    w.anim = Some((w.r, self.now));
                    w.r = s;
                }
                w.tiled = false;
                self.dirty = true;
            } else {
                self.set_geometry(id, Snap::Max);
            }
        }
    }
    fn cycle_windows(&mut self, rev: bool) {
        let vis: Vec<usize> = (0..self.windows.len()).filter(|&i| self.on_screen(&self.windows[i])).collect();
        if vis.len() > 1 {
            if rev {
                let w = self.windows.remove(vis[0]);
                self.windows.insert(*vis.last().unwrap(), w);
            } else {
                let w = self.windows.remove(*vis.last().unwrap());
                self.windows.insert(vis[0], w);
            }
            self.dirty = true;
        }
    }
    fn switch_desktop(&mut self, d: u8) {
        if d < DESKTOPS && d != self.cur {
            self.slide = Some((self.cur, self.now));
            self.cur = d;
            self.capture = None;
            self.drag = Drag::None;
            self.dirty = true;
        }
    }
    fn move_to_desktop(&mut self, d: u8) {
        if d >= DESKTOPS || d == self.cur {
            return;
        }
        if let Some(i) = self.focused_idx() {
            let id = self.windows[i].id;
            self.windows[i].desk = d;
            self.switch_desktop(d);
            self.raise(id);
        }
    }
    fn snap_focused(&mut self, z: Snap) {
        if let Some(i) = self.focused_idx() {
            let id = self.windows[i].id;
            self.set_geometry(id, z);
        }
    }
    fn vertical_key(&mut self, up: bool) {
        let Some(i) = self.focused_idx() else { return };
        let id = self.windows[i].id;
        if up {
            self.set_geometry(id, Snap::Max);
        } else if self.windows[i].tiled {
            self.toggle_max(id);
        } else {
            self.minimize(id);
        }
    }
    fn show_desktop(&mut self) {
        let ids: Vec<(u32, bool)> = self.windows.iter().filter(|w| w.desk == self.cur).map(|w| (w.id, w.minimized)).collect();
        let any_visible = ids.iter().any(|(_, m)| !m);
        for (id, min) in ids {
            if any_visible && !min {
                self.minimize(id);
            } else if !any_visible && min {
                self.restore(id);
            }
        }
    }

    fn set_mode(&mut self, dark: bool) {
        if dark != super::dark() {
            self.fade = Some((gfx::screen().back.clone(), self.now));
        }
        super::set_dark(dark);
        self.dirty = true;
    }

    fn panel_items(&self) -> Vec<(Rect, PItem)> {
        let mut v = Vec::new();
        let y = self.h - PANEL_H;
        v.push((Rect::new(6, y + 4, 40, 32), PItem::Launcher));
        let mut x = 60;
        for i in 0..DESKTOPS {
            v.push((Rect::new(x, y + 9, 26, 22), PItem::Pager(i)));
            x += 30;
        }
        let tasks_x = x + 16;
        let show = Rect::new(self.w - 6, y, 6, PANEL_H);
        let clock_w = 70;
        let clock = self.w - 6 - 10 - clock_w;
        let mode = Rect::new(clock - 8 - 32, y + 4, 32, 32);
        let tasks_end = mode.x - 90;
        v.push((show, PItem::ShowDesktop));
        v.push((mode, PItem::Mode));
        let tasks: Vec<u32> = self.windows.iter().filter(|w| w.desk == self.cur && !matches!(w.state, WinState::Closing(_))).map(|w| w.id).collect();
        if !tasks.is_empty() {
            let avail = (tasks_end - tasks_x).max(60);
            let tw = (avail / tasks.len() as i32).min(200);
            for (i, id) in tasks.iter().enumerate() {
                v.push((Rect::new(tasks_x + i as i32 * tw, y + 4, tw - 4, 32), PItem::Task(*id)));
            }
        }
        v
    }

    fn panel_hit(&self, px: i32, py: i32) -> Option<PItem> {
        if py < self.h - PANEL_H {
            return None;
        }
        self.panel_items().into_iter().find(|(r, _)| r.contains(px, py)).map(|(_, it)| it)
    }

    fn client_rect(w: &Window) -> Rect {
        Rect::new(w.r.x, w.r.y + TITLE_H, w.r.w, w.r.h - TITLE_H)
    }

    fn btn_rect(w: i32, i: i32) -> Rect {
        Rect::new(w - 8 - 32 * (3 - i), (TITLE_H - 24) / 2, 30, 24)
    }
    fn btn_at(w: &Window, px: i32, py: i32) -> Option<i32> {
        (0..3).find(|&i| Self::btn_rect(w.r.w, i).contains(px - w.r.x, py - w.r.y))
    }

    fn window_at(&self, px: i32, py: i32) -> Option<usize> {
        (0..self.windows.len()).rev().find(|&i| {
            let w = &self.windows[i];
            self.active(w) && w.r.contains(px, py)
        })
    }

    fn snap_zone(&self, mx: i32, my: i32) -> Option<Snap> {
        if my <= 1 {
            Some(Snap::Max)
        } else if mx <= 1 {
            Some(Snap::Left)
        } else if mx >= self.w - 2 {
            Some(Snap::Right)
        } else {
            None
        }
    }

    fn launcher_act(&mut self, a: launcher::Act) {
        use launcher::Act;
        match a {
            Act::Open(k) => {
                self.launcher.close();
                let existing = self.windows.iter().rev().find(|w| w.kind == k && k != AppKind::Terminal && !matches!(w.state, WinState::Closing(_))).map(|w| w.id);
                match existing {
                    Some(id) => self.restore(id),
                    None => self.open(k, None),
                }
            }
            Act::Restart => crate::request(Action::Reboot),
            Act::Shutdown => crate::request(Action::Shutdown),
            Act::ToggleMode => {
                let d = !super::dark();
                self.set_mode(d);
            }
            Act::Close => self.launcher.close(),
        }
        self.dirty = true;
    }

    fn handle_mouse_event(&mut self, ev: mouse::MouseEvent) {
        let (mut dx, mut dy) = (ev.dx, ev.dy);
        if ev.abs {
            let nx = (ev.ax * (self.w - 1) / 32767).clamp(0, self.w - 1);
            let ny = (ev.ay * (self.h - 1) / 32767).clamp(0, self.h - 1);
            dx = nx - self.mx;
            dy = ny - self.my;
        }
        self.mx = (self.mx + dx).clamp(0, self.w - 1);
        self.my = (self.my + dy).clamp(0, self.h - 1);
        let (mx, my) = (self.mx, self.my);
        let prev = self.buttons;
        self.buttons = ev.buttons;
        self.dirty = true;

        let down_l = ev.buttons & 1 != 0 && prev & 1 == 0;
        let down_r = ev.buttons & 2 != 0 && prev & 2 == 0;
        let up_l = ev.buttons & 1 == 0 && prev & 1 != 0;

        match self.drag {
            Drag::Move { id, ox, oy } => {
                if ev.buttons & 1 == 0 {
                    self.drag = Drag::None;
                    if let Some(z) = self.snap.take() {
                        self.set_geometry(id, z);
                    }
                } else if let Some(i) = self.idx(id) {
                    let (sw, wh) = (self.w, self.work_h());
                    let win = &mut self.windows[i];
                    if win.tiled {
                        if let Some(s) = win.saved.take() {
                            win.r = Rect::new(mx - s.w / 2, my - TITLE_H / 2, s.w, s.h);
                        }
                        win.tiled = false;
                        self.drag = Drag::Move { id, ox: win.r.w / 2, oy: TITLE_H / 2 };
                    } else {
                        win.r.x = (mx - ox).clamp(-win.r.w + 100, sw - 100);
                        win.r.y = (my - oy).clamp(0, wh - TITLE_H);
                    }
                    let ns = self.snap_zone(mx, my);
                    if ns != self.snap {
                        self.snap_t = self.now;
                    }
                    self.snap = ns;
                }
                return;
            }
            Drag::Resize { id, rx, ry, sx, sy, sw, sh } => {
                if ev.buttons & 1 == 0 {
                    self.drag = Drag::None;
                } else if let Some(i) = self.idx(id) {
                    let (minw, minh) = self.windows[i].app.min_size();
                    let w = &mut self.windows[i];
                    if rx {
                        w.r.w = (sw + mx - sx).max(minw);
                    }
                    if ry {
                        w.r.h = (sh + my - sy).max(minh + TITLE_H);
                    }
                }
                return;
            }
            Drag::None => {}
        }

        if let Some(id) = self.capture {
            if let Some(i) = self.idx(id) {
                let cr = Self::client_rect(&self.windows[i]);
                let kind = if up_l { MouseKind::Up } else { MouseKind::Move };
                self.windows[i].app.mouse(MouseEv { x: mx - cr.x, y: my - cr.y, kind });
            }
            if ev.buttons & 3 == 0 {
                self.capture = None;
            }
            if up_l || self.capture.is_some() {
                return;
            }
        }

        if self.help {
            if down_l || down_r {
                self.help = false;
            }
            return;
        }
        if self.launcher.open {
            if ev.wheel != 0 {
                self.launcher.wheel(ev.wheel, self.h);
            }
            if down_l {
                let on_btn = matches!(self.panel_hit(mx, my), Some(PItem::Launcher));
                if on_btn {
                    self.launcher.close();
                } else if let Some(a) = self.launcher.click(mx, my, self.h) {
                    self.launcher_act(a);
                }
            }
            return;
        }

        if ev.wheel != 0 {
            if let Some(i) = self.window_at(mx, my) {
                let cr = Self::client_rect(&self.windows[i]);
                self.windows[i].app.mouse(MouseEv { x: mx - cr.x, y: my - cr.y, kind: MouseKind::Wheel(ev.wheel) });
            }
        }

        if down_l || down_r {
            if my >= self.h - PANEL_H {
                if down_l {
                    match self.panel_hit(mx, my) {
                        Some(PItem::Launcher) => self.launcher.toggle(),
                        Some(PItem::Pager(d)) => self.switch_desktop(d),
                        Some(PItem::Mode) => {
                            let d = !super::dark();
                            self.set_mode(d);
                        }
                        Some(PItem::ShowDesktop) => self.show_desktop(),
                        Some(PItem::Task(id)) => {
                            let Some(i) = self.idx(id) else { return };
                            let focused = self.focused_idx().map(|f| self.windows[f].id) == Some(id);
                            if self.windows[i].minimized {
                                self.restore(id);
                            } else if focused {
                                self.minimize(id);
                            } else {
                                self.raise(id);
                            }
                        }
                        None => {}
                    }
                } else if let Some(PItem::Task(id)) = self.panel_hit(mx, my) {
                    self.close(id);
                }
                return;
            }
            if let Some(i) = self.window_at(mx, my) {
                let id = self.windows[i].id;
                self.raise(id);
                let i = self.windows.len() - 1;
                let r = self.windows[i].r;
                let (lx, ly) = (mx - r.x, my - r.y);
                if down_l {
                    if ly < TITLE_H {
                        if let Some(b) = Self::btn_at(&self.windows[i], mx, my) {
                            match b {
                                0 => self.minimize(id),
                                1 => self.toggle_max(id),
                                _ => self.close(id),
                            }
                            return;
                        }
                        if self.last_click.1 == id && self.now - self.last_click.0 < 350 {
                            self.toggle_max(id);
                            self.last_click = (0, 0);
                            return;
                        }
                        self.last_click = (self.now, id);
                        self.drag = Drag::Move { id, ox: lx, oy: ly };
                        return;
                    }
                    let edge = 7;
                    let (rx, ry) = (lx >= r.w - edge, ly >= r.h - edge);
                    if (rx || ry) && !self.windows[i].tiled {
                        self.drag = Drag::Resize { id, rx, ry, sx: mx, sy: my, sw: r.w, sh: r.h };
                        return;
                    }
                }
                let cr = Self::client_rect(&self.windows[i]);
                let b = if down_l { 1 } else { 2 };
                self.windows[i].app.mouse(MouseEv { x: mx - cr.x, y: my - cr.y, kind: MouseKind::Down(b) });
                self.capture = Some(id);
            }
        } else if dx != 0 || dy != 0 {
            if let Some(i) = self.window_at(mx, my) {
                if i == self.windows.len() - 1 {
                    let cr = Self::client_rect(&self.windows[i]);
                    if cr.contains(mx, my) {
                        self.windows[i].app.mouse(MouseEv { x: mx - cr.x, y: my - cr.y, kind: MouseKind::Move });
                    }
                }
            }
        }
    }

    fn handle_key(&mut self, e: keyboard::KeyEvent) {
        use keyboard::Key;
        self.dirty = true;
        if self.help {
            self.help = false;
            return;
        }
        if e.key == Key::Super {
            return self.launcher.toggle();
        }
        if e.key == Key::F(1) || (e.alt && e.key == Key::Char('h')) {
            self.help = true;
            self.help_t = self.now;
            return;
        }
        if e.key == Key::F(11) {
            if let Some(i) = self.focused_idx() {
                let id = self.windows[i].id;
                self.toggle_max(id);
            }
            return;
        }
        if e.ctrl && e.alt {
            match e.key {
                Key::Char('t') => return self.open(AppKind::Terminal, None),
                Key::Char('e') => return self.launcher_act(launcher::Act::Open(AppKind::Files)),
                Key::Char('n') => return self.launcher_act(launcher::Act::Open(AppKind::Notes)),
                Key::Char('c') => return self.launcher_act(launcher::Act::Open(AppKind::Calculator)),
                Key::Char('s') => return self.launcher_act(launcher::Act::Open(AppKind::Settings)),
                Key::Char('k') => return self.launcher_act(launcher::Act::Open(AppKind::Clock)),
                Key::Char('d') => return self.show_desktop(),
                Key::Left if e.shift => return self.move_to_desktop(self.cur.saturating_sub(1)),
                Key::Right if e.shift => return self.move_to_desktop(self.cur + 1),
                Key::Left => return self.switch_desktop(self.cur.saturating_sub(1)),
                Key::Right => return self.switch_desktop(self.cur + 1),
                Key::Char(c @ '1'..='4') => return self.switch_desktop(c as u8 - b'1'),
                _ => {}
            }
        }
        if e.alt || e.meta {
            match e.key {
                Key::Tab => return self.cycle_windows(e.shift),
                Key::Char(' ') | Key::F(1) => return self.launcher.toggle(),
                Key::F(4) => {
                    if let Some(i) = self.focused_idx() {
                        let id = self.windows[i].id;
                        self.close(id);
                    }
                    return;
                }
                Key::Left if !e.ctrl => return self.snap_focused(Snap::Left),
                Key::Right if !e.ctrl => return self.snap_focused(Snap::Right),
                Key::Up if !e.ctrl => return self.vertical_key(true),
                Key::Down if !e.ctrl => return self.vertical_key(false),
                Key::Char('m') => {
                    if let Some(i) = self.focused_idx() {
                        let id = self.windows[i].id;
                        self.minimize(id);
                    }
                    return;
                }
                Key::Char('t') if e.meta => return self.open(AppKind::Terminal, None),
                Key::Char('e') if e.meta => return self.launcher_act(launcher::Act::Open(AppKind::Files)),
                Key::Char('d') if e.meta => return self.show_desktop(),
                _ => {}
            }
        }
        if self.launcher.open {
            if let Some(a) = self.launcher.key(e, self.h) {
                self.launcher_act(a);
            }
            return;
        }
        if let Some(i) = self.focused_idx() {
            self.windows[i].app.key(e);
        }
    }

    fn process_actions(&mut self) {
        for a in take_actions() {
            match a {
                Action::Open(k, arg) => self.open(k, arg),
                Action::SetDark(d) => self.set_mode(d),
                Action::Reboot => {
                    let _ = kernel::fs::fs().sync();
                    kernel::arch::reboot()
                }
                Action::Shutdown => {
                    let _ = kernel::fs::fs().sync();
                    self.shutdown_screen();
                    kernel::arch::shutdown()
                }
            }
        }
    }

    fn shutdown_screen(&mut self) {
        let c = gfx::canvas();
        c.fill(0x000000);
        let msg = "Goodbye";
        let w = gfx::text_width_sz(msg, 28, true);
        c.text_sz((self.w - w) / 2, self.h / 2 - 18, msg, 0xFFFFFF, 28, true);
        gfx::present();
    }

    fn tick(&mut self, now: u64) {
        self.now = now;
        let mut i = 0;
        while i < self.windows.len() {
            let w = &mut self.windows[i];
            match w.state {
                WinState::Opening(t) | WinState::Restoring(t) => {
                    self.dirty = true;
                    if now - t >= ANIM_MS {
                        w.state = WinState::Normal;
                    }
                }
                WinState::Closing(t) if now - t >= ANIM_MS => {
                    self.windows.remove(i);
                    self.dirty = true;
                    continue;
                }
                WinState::Minimizing(t) if now - t >= ANIM_MS => {
                    w.minimized = true;
                    w.state = WinState::Normal;
                    self.dirty = true;
                }
                WinState::Closing(_) | WinState::Minimizing(_) => self.dirty = true,
                WinState::Normal => {}
            }
            if let Some((_, t)) = w.anim {
                self.dirty = true;
                if now - t >= GEO_MS {
                    w.anim = None;
                }
            }
            if w.app.wants_close() && w.state == WinState::Normal {
                w.state = WinState::Closing(now);
            }
            if w.desk == self.cur && w.app.tick(now) {
                self.dirty = true;
            }
            i += 1;
        }
        if let Some((_, t)) = self.slide {
            self.dirty = true;
            if now - t >= DESK_MS {
                self.slide = None;
            }
        }
        if self.snap.is_some() && now - self.snap_t < FADE_MS + 40 {
            self.dirty = true;
        }
        if self.launcher.animating(now) || (self.help && now - self.help_t < FADE_MS + 40) {
            self.dirty = true;
        }
        if let Some((_, t)) = &self.fade {
            self.dirty = true;
            if now - *t >= 260 {
                self.fade = None;
            }
        }
        if now - self.last_time_poll >= 500 {
            self.last_time_poll = now;
            let t = rtc::now();
            if t != self.time {
                self.time = t;
                self.dirty = true;
            }
        }
        if now - self.last_sync >= 3000 {
            self.last_sync = now;
            let f = kernel::fs::fs();
            if f.dirty && kernel::drivers::ata::sectors() > 0 {
                let _ = f.sync();
                self.dirty = true;
            }
        }
    }

    fn make_wall(&mut self) {
        let dark = super::dark();
        let n = (self.w * self.h) as usize;
        if self.wall.len() == n && self.wall_dark == dark {
            return;
        }
        self.wall_dark = dark;
        let (w, h) = (self.w, self.h);
        let top = col::wall_b();
        let bot = col::wall_a();
        let glow = col::wall_glow();
        let fg = col::fg();
        let (gx, gy) = (w / 2, h * 62 / 100);
        let rad = (h * 80 / 100).max(1);
        let r2 = (rad as i64) * (rad as i64);
        let mut wall = alloc::vec![0u32; n];
        for y in 0..h {
            let base = gfx::lerp(top, bot, (y * 255 / h.max(1)) as u32);
            for x in 0..w {
                let (dx, dy) = ((x - gx) as i64, (y - gy) as i64);
                let d2 = dx * dx + dy * dy;
                let mut px = base;
                if d2 < r2 {
                    let t = ((r2 - d2) * 256 / r2) as u32;
                    px = gfx::blend(px, glow, t * t * 46 / 65536);
                }
                if x % 24 == 12 && y % 24 == 12 {
                    px = gfx::blend(px, fg, 34);
                }
                wall[(y * w + x) as usize] = px;
            }
        }
        self.wall = wall;
    }

    fn render(&mut self) {
        self.make_wall();
        let screen = gfx::canvas();
        screen.blit(0, 0, &self.wall, self.w, self.h);
        let ts = ((self.h / 3).clamp(160, 360) / 16) * 16;
        let ty = self.work_h() / 2 - ts * 6 / 10;
        let tx = (self.w - ts) / 2;
        let tile = gfx::blend(col::wall_a(), col::accent(), 24);
        icons::draw(&screen, Icon::About, tx, ty, ts, tile, gfx::blend(col::wall_a(), col::accent(), 120));
        if !self.windows.iter().any(|w| w.desk == self.cur && !w.minimized) {
            let hint = "Alt + Space  search      F1  shortcuts";
            let hw = gfx::text_width(hint);
            screen.text_a((self.w - hw) / 2, ty + ts + 28, hint, col::fg(), 110);
        }

        let focused = self.focused_idx();
        let now = self.now;
        let (mx, my) = (self.mx, self.my);
        let task_rects: Vec<(u32, Rect)> = self.panel_items().into_iter().filter_map(|(r, it)| if let PItem::Task(id) = it { Some((id, r)) } else { None }).collect();
        let slide = self.slide.map(|(f, t)| (f, ease(now, t, DESK_MS)));
        let dir = slide.map(|(f, _)| if self.cur > f { 1 } else { -1 }).unwrap_or(1);
        for i in 0..self.windows.len() {
            let (desk, minimized, id) = (self.windows[i].desk, self.windows[i].minimized, self.windows[i].id);
            if minimized {
                continue;
            }
            let dx = if desk == self.cur {
                match slide {
                    Some((_, e)) => dir * (256 - e) * self.w / 256,
                    None => 0,
                }
            } else if let Some((f, e)) = slide {
                if f == desk { -dir * e * self.w / 256 } else { continue }
            } else {
                continue;
            };
            let tr = task_rects.iter().find(|(tid, _)| *tid == id).map(|(_, r)| *r);
            Self::draw_window(&screen, &mut self.windows[i], focused == Some(i), mx, my, now, dx, tr);
        }
        if let Some(z) = self.snap {
            let r = match z {
                Snap::Left => Rect::new(6, 6, self.w / 2 - 9, self.work_h() - 12),
                Snap::Right => Rect::new(self.w / 2 + 3, 6, self.w / 2 - 9, self.work_h() - 12),
                Snap::Max => Rect::new(6, 6, self.w - 12, self.work_h() - 12),
            };
            let e = ease(now, self.snap_t, FADE_MS) as u32;
            screen.fill_round(r.x, r.y, r.w, r.h, 12, col::accent(), 46 * e / 256);
            screen.ring_round(r.x, r.y, r.w, r.h, 12, col::accent(), 200 * e / 256);
        }
        self.draw_panel(&screen);
        if let Some(e) = self.launcher.progress(now) {
            self.draw_launcher(&screen, e);
        }
        if self.help {
            self.draw_help(&screen);
        }
        if let Some((old, t)) = &self.fade {
            let e = ease(now, *t, 260) as u32;
            let s = gfx::screen();
            if old.len() == s.back.len() {
                for i in 0..old.len() {
                    s.back[i] = gfx::blend(old[i], s.back[i], e * 255 / 256);
                }
            }
        }
        self.draw_cursor(&screen);
    }

    fn draw_launcher(&self, screen: &Canvas, e: i32) {
        let (mx, my) = (self.mx, self.my);
        if e >= 256 {
            return self.launcher.draw(screen, mx, my, 0);
        }
        let r = self.launcher.rect(self.h);
        let m = 28;
        let (rx, ry) = ((r.x - m).max(0), (r.y - m).max(0));
        let (rw, rh) = ((r.w + 2 * m).min(self.w - rx), (r.h + 2 * m).min(self.h - ry));
        let mut snap = Vec::with_capacity((rw * rh) as usize);
        for j in 0..rh {
            for i in 0..rw {
                snap.push(screen.get(rx + i, ry + j));
            }
        }
        self.launcher.draw(screen, mx, my, (256 - e) * 22 / 256);
        let a = (e * 255 / 256) as u32;
        for j in 0..rh {
            for i in 0..rw {
                let cur = screen.get(rx + i, ry + j);
                let old = snap[(j * rw + i) as usize];
                if cur != old {
                    screen.pixel(rx + i, ry + j, gfx::blend(old, cur, a));
                }
            }
        }
    }

    fn draw_help(&self, c: &Canvas) {
        let e = ease(self.now, self.help_t, FADE_MS) as u32;
        c.blend_rect(0, 0, self.w, self.h, 0x000000, 120 * e / 256);
        let rows: [(&str, &str); 12] = [
            ("Alt + Space   /   Super", "Application launcher"),
            ("Alt + Tab   (+ Shift)", "Switch windows"),
            ("Alt + F4", "Close window"),
            ("Alt + Left / Right", "Snap window to left / right half"),
            ("Alt + Up / Down", "Maximize / restore or minimize"),
            ("F11", "Maximize / restore"),
            ("Alt + M", "Minimize window"),
            ("Ctrl + Alt + T / E / N", "Terminal / Files / Notes"),
            ("Ctrl + Alt + Left / Right", "Switch virtual desktop (or 1-4)"),
            ("Ctrl + Alt + Shift + Left / Right", "Move window to another desktop"),
            ("Ctrl + Alt + D", "Show desktop"),
            ("F1   /   Alt + H", "This cheat sheet"),
        ];
        let (pw, ph) = (640.min(self.w - 24), 92 + rows.len() as i32 * 30 + 16);
        let (px, py) = ((self.w - pw) / 2, ((self.work_h() - ph) / 2 + (256 - e as i32) * 14 / 256).max(8));
        let a = e;
        c.shadow(px, py, pw, ph, 14, 18, 120 * a / 256, 8);
        c.fill_round(px, py, pw, ph, 14, col::win(), 255 * a / 256);
        c.ring_round(px, py, pw, ph, 14, col::accent(), 120 * a / 256);
        if a < 200 {
            return;
        }
        c.text_sz(px + 28, py + 22, "Keyboard shortcuts", col::fg(), 22, true);
        c.text(px + 28, py + 54, "Press any key to close", col::dim());
        for (i, (k, d)) in rows.iter().enumerate() {
            let y = py + 90 + i as i32 * 30;
            let kw = gfx::text_width(k) + 18;
            c.fill_round(px + 24, y, kw, 24, 6, col::raised(), 255);
            c.ring_round(px + 24, y, kw, 24, 6, col::accent(), 70);
            c.text_center_y(px + 33, y, 24, k, col::accent());
            c.text_center_y(px + 24 + 300, y, 24, d, col::fg());
        }
    }

    fn draw_window(c: &Canvas, w: &mut Window, focused: bool, mx: i32, my: i32, now: u64, dx: i32, task: Option<Rect>) {
        let (ww, wh) = (w.r.w, w.r.h);
        if w.surf.len() != (ww * wh) as usize {
            w.surf = vec![col::win(); (ww * wh) as usize];
        }
        let full = Rect::new(w.r.x + dx, w.r.y, ww, wh);
        let tgt = task.unwrap_or(Rect::new(full.x + full.w / 2 - 60, c.h - PANEL_H, 120, 30));
        let mut dr = full;
        let mut alpha = 255u32;
        if let Some((from, t0)) = w.anim {
            dr = lerp_rect(Rect::new(from.x + dx, from.y, from.w, from.h), full, ease(now, t0, GEO_MS));
        }
        match w.state {
            WinState::Opening(t) => {
                let e = ease(now, t, ANIM_MS);
                alpha = (e * 255 / 256) as u32;
                dr = scale_rect(full, 232 + 24 * e / 256);
            }
            WinState::Restoring(t) => {
                let e = ease(now, t, ANIM_MS);
                alpha = (e * 255 / 256) as u32;
                dr = lerp_rect(tgt, full, e);
            }
            WinState::Closing(t) => {
                let e = ease(now, t, ANIM_MS);
                alpha = (255 - e * 255 / 256) as u32;
                dr = scale_rect(full, 256 - 22 * e / 256);
            }
            WinState::Minimizing(t) => {
                let e = ease(now, t, ANIM_MS);
                alpha = (255 - e * 255 / 256) as u32;
                dr = lerp_rect(full, tgt, e);
            }
            WinState::Normal => {}
        }

        let sc = Canvas::new(w.surf.as_mut_ptr(), ww as usize, ww as usize, wh as usize);
        sc.fill(col::win());
        let tb = if focused { gfx::blend(col::titlebar(), col::accent(), 10) } else { col::titlebar_off() };
        sc.fill_rect(0, 0, ww, TITLE_H, tb);
        if focused {
            sc.fill_rect(0, TITLE_H - 2, ww, 2, col::accent());
        } else {
            sc.hspan(0, TITLE_H - 1, ww, col::fg(), 22);
        }
        let ic = if focused { w.kind.color() } else { gfx::blend(w.kind.color(), tb, 110) };
        icons::draw(&sc, w.kind.icon(), 12, (TITLE_H - 18) / 2, 18, ic, tb);
        let mut title = w.app.title();
        let maxw = ww - 8 - 32 * 3 - 80;
        while gfx::text_width(&title) > maxw && title.len() > 3 {
            title.pop();
        }
        let tw = gfx::text_width(&title);
        sc.text_center_y((ww - tw) / 2, 0, TITLE_H - 2, &title, if focused { col::fg() } else { col::dim() });
        for i in 0..3 {
            let b = Self::btn_rect(ww, i);
            let hov = b.contains(mx - dx - w.r.x, my - w.r.y);
            let closing = i == 2;
            let solid = hov && closing;
            let mut bgc = tb;
            if hov {
                bgc = if solid { col::danger() } else { gfx::blend(tb, col::accent(), 70) };
                sc.fill_round(b.x, b.y, b.w, b.h, 6, bgc, 255);
            }
            let gc = if solid { 0xFFFFFF } else if focused { col::fg() } else { col::dim() };
            let (cx, cy) = (b.x + b.w / 2, b.y + b.h / 2);
            match i {
                0 => sc.hspan(cx - 5, cy + 2, 11, gc, 255),
                1 => {
                    if w.tiled {
                        sc.rect_outline(cx - 3, cy - 5, 9, 9, gc, 255);
                        sc.fill_rect(cx - 4, cy - 2, 7, 7, bgc);
                        sc.rect_outline(cx - 5, cy - 3, 9, 9, gc, 255);
                    } else {
                        sc.rect_outline(cx - 5, cy - 5, 11, 11, gc, 255);
                    }
                }
                _ => {
                    sc.line(cx - 4, cy - 4, cx + 4, cy + 4, gc, 255);
                    sc.line(cx - 4, cy + 4, cx + 4, cy - 4, gc, 255);
                    sc.line(cx - 4, cy - 3, cx + 3, cy + 4, gc, 120);
                    sc.line(cx - 3, cy - 4, cx + 4, cy + 3, gc, 120);
                }
            }
        }
        let client = sc.sub(0, TITLE_H, ww, wh - TITLE_H);
        w.app.draw(&client, focused);

        let r = if w.tiled && w.anim.is_none() { 0 } else { RADIUS };
        if !(w.tiled && w.anim.is_none()) && alpha > 40 {
            c.shadow(dr.x, dr.y, dr.w, dr.h, r, 16, (if focused { 120 } else { 64 }) * alpha / 255, 7);
        }
        Self::composite_scaled(c, dr, &w.surf, ww, wh, r, alpha);
        if focused {
            c.ring_round(dr.x, dr.y, dr.w, dr.h, r, col::accent(), 170 * alpha / 255);
        } else {
            c.ring_round(dr.x, dr.y, dr.w, dr.h, r, col::fg(), 34 * alpha / 255);
        }
    }

    fn composite_scaled(c: &Canvas, d: Rect, src: &[u32], sw: i32, sh: i32, r: i32, alpha: u32) {
        if d.w == sw && d.h == sh {
            return Self::composite(c, d.x, d.y, src, sw, sh, r, alpha);
        }
        let r = r.min(d.w / 2).min(d.h / 2);
        let i0 = (-d.x).max(0);
        let i1 = d.w.min(c.w - d.x);
        for j in 0..d.h {
            let y = d.y + j;
            if y < 0 || y >= c.h {
                continue;
            }
            let sy = (j * sh / d.h).min(sh - 1);
            let row = &src[(sy * sw) as usize..((sy + 1) * sw) as usize];
            let corner = r > 0 && (j < r || j >= d.h - r);
            for i in i0..i1 {
                let sx = (i * sw / d.w).min(sw - 1);
                let cov = if corner && (i < r || i >= d.w - r) { Canvas::rr_cov(i, j, d.w, d.h, r) } else { 255 };
                let a = cov * alpha / 255;
                if a >= 255 {
                    c.pixel(d.x + i, y, row[sx as usize]);
                } else if a > 0 {
                    c.pixel_a(d.x + i, y, row[sx as usize], a);
                }
            }
        }
    }

    fn composite(c: &Canvas, x: i32, y: i32, src: &[u32], w: i32, h: i32, r: i32, alpha: u32) {
        for j in 0..h {
            let row = &src[(j * w) as usize..((j + 1) * w) as usize];
            let corner = r > 0 && (j < r || j >= h - r);
            if alpha >= 255 && !corner {
                c.blit(x, y + j, row, w, 1);
                continue;
            }
            for i in 0..w {
                let cov = if corner && (i < r || i >= w - r) { Canvas::rr_cov(i, j, w, h, r) } else { 255 };
                let a = cov * alpha / 255;
                if a >= 255 {
                    c.pixel(x + i, y + j, row[i as usize]);
                } else {
                    c.pixel_a(x + i, y + j, row[i as usize], a);
                }
            }
        }
    }

    fn draw_panel(&self, c: &Canvas) {
        let y0 = self.h - PANEL_H;
        c.fill_rect(0, y0, self.w, PANEL_H, col::panel());
        c.hspan(0, y0, self.w, col::accent(), 80);
        let focused_id = self.focused_idx().map(|i| self.windows[i].id);
        let items = self.panel_items();
        let (mx, my) = (self.mx, self.my);
        for (r, it) in &items {
            let hov = r.contains(mx, my);
            match it {
                PItem::Launcher => {
                    if self.launcher.open || hov {
                        c.fill_round(r.x, r.y, r.w, r.h, 7, col::accent(), if self.launcher.open { 60 } else { 30 });
                    }
                    icons::draw(c, Icon::About, r.x + 8, r.y + 4, 24, col::accent(), if self.launcher.open { gfx::blend(col::panel(), col::accent(), 60) } else if hov { gfx::blend(col::panel(), col::accent(), 30) } else { col::panel() });
                }
                PItem::Pager(d) => {
                    let cur = *d == self.cur;
                    if cur {
                        c.fill_round(r.x, r.y, r.w, r.h, 5, col::accent(), 255);
                    } else {
                        c.ring_round(r.x, r.y, r.w, r.h, 5, col::fg(), if hov { 130 } else { 50 });
                    }
                    let n = format!("{}", d + 1);
                    let nw = gfx::text_width_sz(&n, 12, false);
                    c.text_sz(r.x + (r.w - nw) / 2, r.y + 3, &n, if cur { col::on_accent() } else { col::dim() }, 12, false);
                    let count = self.windows.iter().filter(|w| w.desk == *d).count().min(4) as i32;
                    for k in 0..count {
                        c.fill_rect(r.x + 3 + k * 5, r.y + r.h - 4, 3, 2, if cur { col::on_accent() } else { col::dim() });
                    }
                }
                PItem::Task(id) => {
                    if let Some(w) = self.windows.iter().find(|w| w.id == *id) {
                        let active = focused_id == Some(*id);
                        if active {
                            c.fill_round(r.x, r.y, r.w, r.h, 7, col::accent(), 44);
                            c.fill_round(r.x + 10, r.y + r.h - 3, r.w - 20, 2, 1, col::accent(), 255);
                        } else if hov {
                            c.fill_round(r.x, r.y, r.w, r.h, 7, col::accent(), 22);
                        }
                        let tc = if w.minimized { col::faint() } else if active { col::fg() } else { col::dim() };
                        let pbg = if active { gfx::blend(col::panel(), col::accent(), 44) } else if hov { gfx::blend(col::panel(), col::accent(), 22) } else { col::panel() };
                        icons::draw(c, w.kind.icon(), r.x + 10, r.y + 8, 16, if w.minimized { gfx::blend(w.kind.color(), pbg, 120) } else { w.kind.color() }, pbg);
                        let mut t = w.app.title();
                        let maxw = r.w - 40;
                        let mut cut = false;
                        while gfx::text_width(&t) > maxw && t.len() > 1 {
                            t.pop();
                            cut = true;
                        }
                        if cut {
                            t.push_str("..");
                        }
                        c.text_center_y(r.x + 34, r.y, r.h, &t, tc);
                    }
                }
                PItem::Mode => {
                    if hov {
                        c.fill_round(r.x, r.y, r.w, r.h, 7, col::accent(), 24);
                    }
                    let ic = if super::dark() { Icon::Moon } else { Icon::Sun };
                    let icc = col::dim();
                    icons::draw(c, ic, r.x + 8, r.y + 8, 16, icc, if hov { gfx::blend(col::panel(), col::accent(), 24) } else { col::panel() });
                }
                PItem::ShowDesktop => {
                    c.vline(r.x, r.y + 6, r.h - 12, col::fg(), if hov { 160 } else { 50 });
                    if hov {
                        c.blend_rect(r.x + 1, r.y + 1, r.w - 1, r.h - 1, col::fg(), 20);
                    }
                }
            }
        }
        let t = self.time;
        let clock_x = self.w - 6 - 10 - 70;
        let hh = format!("{:02}:{:02}", t.hour, t.min);
        let tw = gfx::text_width_sz(&hh, 15, true);
        c.text_sz(clock_x + (70 - tw) / 2, y0 + 3, &hh, col::fg(), 15, true);
        let date = format!("{} {}", t.day, rtc::MONTHS[(t.month as usize).clamp(1, 12) - 1]);
        let dw = gfx::text_width_sz(&date, 12, false);
        c.text_sz(clock_x + (70 - dw) / 2, y0 + 21, &date, col::dim(), 12, false);
        let cpu = format!("CPU {}%", CPU_PCT.load(Ordering::Relaxed));
        let cw = gfx::text_width_sz(&cpu, 12, false);
        c.text_sz(clock_x - 8 - 32 - 12 - cw, y0 + 12, &cpu, col::faint(), 12, false);
    }

    fn draw_cursor(&self, c: &Canvas) {
        const SHAPE: [&str; 19] = [
            "#           ", "##          ", "#.#         ", "#..#        ", "#...#       ", "#....#      ",
            "#.....#     ", "#......#    ", "#.......#   ", "#........#  ", "#.....#####.", "#..#..#     ",
            "#.# #..#    ", "##  #..#    ", "#    #..#   ", "     #..#   ", "      #..#  ", "      #..#  ",
            "       ##   ",
        ];
        for (j, row) in SHAPE.iter().enumerate() {
            for (i, ch) in row.bytes().enumerate() {
                if ch != b' ' {
                    c.pixel_a(self.mx + i as i32 + 1, self.my + j as i32 + 2, 0, 60);
                }
            }
        }
        for (j, row) in SHAPE.iter().enumerate() {
            for (i, ch) in row.bytes().enumerate() {
                match ch {
                    b'#' => c.pixel(self.mx + i as i32, self.my + j as i32, 0x0A0A0A),
                    b'.' => c.pixel(self.mx + i as i32, self.my + j as i32, 0xFFFFFF),
                    _ => {}
                }
            }
        }
    }

    pub fn first_frame(&mut self) {
        let from = gfx::screen().back.clone();
        self.now = pit::ms();
        self.render();
        let to = gfx::screen().back.clone();
        for step in 1..=10u32 {
            let a = step * 255 / 10;
            {
                let s = gfx::screen();
                for i in 0..s.back.len() {
                    s.back[i] = gfx::blend(from[i], to[i], a);
                }
            }
            gfx::present();
            let t = pit::ms() + 16;
            while pit::ms() < t {
                kernel::arch::wait_for_interrupt();
            }
        }
        self.dirty = true;
    }

    pub fn run(&mut self) -> ! {
        let mut last_frame = 0u64;
        let mut busy = 0u64;
        let mut win_start = kernel::arch::rdtsc();
        let mut frames = 0u32;
        let mut last_stat = pit::ms();
        loop {
            let t0 = kernel::arch::rdtsc();
            crate::poll_hook();
            while let Some(m) = mouse::pop() {
                self.handle_mouse_event(m);
            }
            while let Some(k) = keyboard::pop() {
                self.handle_key(k);
            }
            self.process_actions();
            let now = pit::ms();
            if now - last_frame >= 14 {
                last_frame = now;
                self.tick(now);
                if self.dirty {
                    self.dirty = false;
                    self.render();
                    gfx::present();
                    frames += 1;
                }
            }
            busy += kernel::arch::rdtsc() - t0;
            if now - last_stat >= 500 {
                let total = kernel::arch::rdtsc() - win_start;
                CPU_PCT.store((busy * 100 / total.max(1)).min(100) as u32, Ordering::Relaxed);
                FPS.store(frames * 1000 / (now - last_stat).max(1) as u32, Ordering::Relaxed);
                frames = 0;
                busy = 0;
                win_start = kernel::arch::rdtsc();
                last_stat = now;
            }
            kernel::arch::wait_for_interrupt();
        }
    }
}
