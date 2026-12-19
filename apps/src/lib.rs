#![no_std]
#![allow(static_mut_refs, clippy::missing_safety_doc)]

extern crate alloc;

pub mod about;
pub mod files;
pub mod monitor;
mod netcmds;
pub mod notes;
pub mod paint;
pub mod shell;
pub mod snake;
pub mod terminal;

use alloc::boxed::Box;
use alloc::string::String;
use wm::app::{App, AppKind};

pub fn create(kind: AppKind, arg: Option<String>) -> Option<Box<dyn App>> {
    Some(match kind {
        AppKind::Terminal => Box::new(terminal::Terminal::with_startup(arg)),
        AppKind::Files => Box::new(files::Files::new(arg)),
        AppKind::Notes => Box::new(notes::Notes::new(arg)),
        AppKind::Monitor => Box::new(monitor::Monitor::new()),
        AppKind::Snake => Box::new(snake::Snake::new()),
        AppKind::Paint => Box::new(paint::Paint::new()),
        AppKind::About => Box::new(about::About::new()),
        _ => return None,
    })
}
