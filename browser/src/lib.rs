#![no_std]
#![allow(static_mut_refs, clippy::missing_safety_doc)]

extern crate alloc;

mod browser;
mod css;
mod errpage;
mod gif;
mod html;
mod imgdec;
mod svg;
mod webp;

pub use browser::Browser;
