#![no_std]
#![allow(static_mut_refs, clippy::missing_safety_doc)]

extern crate alloc;

pub mod app;
pub mod desktop;
pub mod launcher;
pub mod widgets;

use kernel::util::Global;
use alloc::vec::Vec;
use app::Action;
use core::sync::atomic::{AtomicBool, Ordering};

static DARK: AtomicBool = AtomicBool::new(true);
static ACTIONS: Global<Vec<Action>> = Global::new();

pub fn dark() -> bool {
    DARK.load(Ordering::Relaxed)
}
pub fn set_dark(d: bool) {
    DARK.store(d, Ordering::Relaxed);
}
pub fn mode_name() -> &'static str {
    if dark() { "dark" } else { "light" }
}

pub fn init() {
    ACTIONS.set(Vec::new());
}
pub fn request(a: Action) {
    ACTIONS.get().push(a);
}
pub fn take_actions() -> Vec<Action> {
    core::mem::take(ACTIONS.get())
}

pub const PANEL_H: i32 = 40;
pub const TITLE_H: i32 = 32;

pub mod col {
    use super::dark;
    use gfx::rgb;
    macro_rules! pick {
        ($d:expr, $l:expr) => {
            if dark() { $d } else { $l }
        };
    }
    pub fn win() -> u32 { pick!(rgb(24, 26, 34), rgb(251, 252, 254)) }
    pub fn win_alt() -> u32 { pick!(rgb(19, 21, 28), rgb(243, 245, 250)) }
    pub fn panel() -> u32 { pick!(rgb(15, 17, 24), rgb(236, 240, 247)) }
    pub fn raised() -> u32 { pick!(rgb(40, 43, 55), rgb(228, 233, 242)) }
    pub fn titlebar() -> u32 { pick!(rgb(31, 34, 45), rgb(228, 233, 243)) }
    pub fn titlebar_off() -> u32 { pick!(rgb(23, 25, 33), rgb(241, 244, 249)) }
    pub fn fg() -> u32 { pick!(rgb(234, 238, 247), rgb(26, 30, 42)) }
    pub fn dim() -> u32 { pick!(rgb(150, 158, 178), rgb(98, 106, 124)) }
    pub fn faint() -> u32 { pick!(rgb(90, 97, 116), rgb(160, 168, 184)) }
    pub fn accent() -> u32 { pick!(rgb(140, 160, 245), rgb(84, 100, 214)) }
    pub fn on_accent() -> u32 { pick!(rgb(16, 18, 34), rgb(255, 255, 255)) }
    pub fn danger() -> u32 { pick!(rgb(240, 130, 140), rgb(205, 70, 80)) }
    pub fn good() -> u32 { pick!(rgb(140, 200, 170), rgb(50, 140, 100)) }
    pub fn inv() -> u32 { pick!(rgb(14, 16, 22), rgb(250, 251, 254)) }
    pub fn wall_a() -> u32 { pick!(rgb(0, 0, 0), rgb(240, 241, 245)) }
    pub fn wall_b() -> u32 { pick!(rgb(25, 22, 36), rgb(241, 235, 246)) }
    pub fn wall_glow() -> u32 { pick!(rgb(70, 90, 190), rgb(255, 255, 255)) }
}

use alloc::boxed::Box;
use alloc::string::String;

pub type AppFactory = fn(app::AppKind, Option<String>) -> Box<dyn app::App>;
static mut FACTORY: Option<AppFactory> = None;
static mut POLL: Option<fn()> = None;

pub fn set_app_factory(f: AppFactory) {
    unsafe { FACTORY = Some(f) };
}
pub fn set_poll_hook(f: fn()) {
    unsafe { POLL = Some(f) };
}
pub(crate) fn make_app(kind: app::AppKind, arg: Option<String>) -> Box<dyn app::App> {
    match unsafe { FACTORY } {
        Some(f) => f(kind, arg),
        None => panic!("no app factory registered"),
    }
}
pub(crate) fn poll_hook() {
    if let Some(f) = unsafe { POLL } {
        f();
    }
}
