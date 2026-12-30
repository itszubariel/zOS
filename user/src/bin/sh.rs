#![no_std]
#![no_main]

extern crate alloc;

use alloc::string::{String, ToString};
use alloc::vec::Vec;
use ulib::{print, println};

struct Stage {
    words: Vec<String>,
    out: Option<(String, bool)>,
    input: Option<String>,
}

