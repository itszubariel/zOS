#![no_std]
#![no_main]

extern crate alloc;

use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;
use ulib::gui::{self, Button, Event, Key, Mods, Window};

const TOOL_H: i32 = 44;
const STATUS_H: i32 = 28;
const GUTTER: i32 = 52;
const CW: i32 = 9;
const CH: i32 = 19;

fn hit(px: i32, py: i32, x: i32, y: i32, w: i32, h: i32) -> bool {
    px >= x && py >= y && px < x + w && py < y + h
}

fn basename(p: &str) -> &str {
    p.rsplit('/').next().unwrap_or(p)
}

struct Notes {
    path: Option<String>,
    lines: Vec<Vec<u8>>,
    cx: usize,
    cy: usize,
    top: usize,
    left: usize,
    modified: bool,
    status: String,
    mx: i32,
    my: i32,
    rows: usize,
    cols: usize,
    blink: bool,
    last_blink: u64,
    focused: bool,
}

impl Notes {
    fn blank() -> Notes {
        Notes {
            path: None,
            lines: vec![Vec::new()],
            cx: 0,
            cy: 0,
            top: 0,
            left: 0,
            modified: false,
            status: String::from("Ctrl+S to save"),
            mx: -1,
            my: -1,
            rows: 10,
            cols: 40,
            blink: true,
            last_blink: 0,
            focused: true,
        }
    }

