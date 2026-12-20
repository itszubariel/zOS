#![no_std]
#![allow(static_mut_refs, clippy::missing_safety_doc)]

extern crate alloc;

mod browser;
mod errpage;
mod html;
mod imgdec;

pub use browser::Browser;
