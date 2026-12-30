#![no_std]
#![allow(static_mut_refs, clippy::missing_safety_doc)]

extern crate alloc;

pub mod about;
pub mod calculator;
pub mod clock;
pub mod files;
pub mod monitor;
mod netcmds;
mod pkg;
pub mod paint;
pub mod settings;
pub mod shell;
pub mod remote;
pub mod terminal;
pub mod viewer;
pub mod player;

use alloc::boxed::Box;
use alloc::string::String;
use wm::app::{App, AppKind};

pub fn create(kind: AppKind, arg: Option<String>) -> Option<Box<dyn App>> {
    Some(match kind {
        AppKind::Terminal => Box::new(terminal::Terminal::with_startup(arg)),
        AppKind::Files => Box::new(files::Files::new(arg)),
        AppKind::Notes => {
            let args: alloc::vec::Vec<String> = arg.into_iter().collect();
            Box::new(remote::Remote::launch("/bin/notes", &args, AppKind::Notes.default_size(), (380, 240), "Notes"))
        }
        AppKind::Monitor => Box::new(monitor::Monitor::new()),
        AppKind::Snake => Box::new(remote::Remote::launch("/bin/snake", &[], AppKind::Snake.default_size(), (520, 460), "Snake")),
        AppKind::Paint => Box::new(paint::Paint::new()),
        AppKind::About => Box::new(about::About::new()),
        AppKind::Calculator => Box::new(calculator::Calculator::new()),
        AppKind::Settings => Box::new(settings::Settings::new()),
        AppKind::Clock => Box::new(clock::Clock::new()),
        AppKind::Viewer => Box::new(viewer::Viewer::new(arg)),
        AppKind::Player => Box::new(player::Player::new(arg)),
        _ => return None,
    })
}
