#![no_std]
#![allow(static_mut_refs, clippy::missing_safety_doc)]

extern crate alloc;

pub mod arch;
pub mod drivers;
pub mod fs;
pub mod mem;
pub mod proc;
pub mod util;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
