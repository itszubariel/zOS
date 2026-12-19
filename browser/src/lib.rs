#![no_std]
#![allow(static_mut_refs, clippy::missing_safety_doc)]

extern crate alloc;

mod browser;
mod html;
mod imgdec;

pub use browser::Browser;
