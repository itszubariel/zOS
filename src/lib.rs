#![no_std]
#![allow(static_mut_refs, clippy::missing_safety_doc)]

extern crate alloc;

pub mod apps;
pub mod arch;
pub mod boot;
pub mod drivers;
pub mod fs;
pub mod gfx;
pub mod gui;
pub mod mem;
pub mod net;
pub mod panic;
pub mod shell;
pub mod util;

use core::sync::atomic::{AtomicU64, Ordering};

pub const VERSION: &str = "0.5.0";
static RAM: AtomicU64 = AtomicU64::new(0);
pub fn ram_bytes() -> u64 {
    RAM.load(Ordering::Relaxed)
}

fn vga_fatal(msg: &str) -> ! {
    let vga = 0xb8000 as *mut u16;
    for (i, b) in msg.bytes().enumerate() {
        unsafe { vga.add(i).write_volatile(0x4f00 | b as u16) };
    }
    loop {
        arch::cli();
        unsafe { core::arch::asm!("hlt") };
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn kernel_main(mbi: usize) -> ! {
    arch::dbg("kernel_main\n");
    mem::heap::ALLOCATOR.init();
    let info = mem::multiboot::parse(mbi);
    RAM.store(info.ram_bytes, Ordering::Relaxed);
    arch::dbg("multiboot parsed\n");
    let fb = match info.fb {
        Some(fb) if fb.bpp == 32 || fb.bpp == 24 => fb,
        _ => vga_fatal("zOS needs a 24/32-bit linear framebuffer (GRUB gfxpayload)"),
    };
    arch::gdt::init();
    arch::idt::init();
    arch::dbg("gdt+idt ok\n");
    gfx::init(fb);
    gfx::font::init();
    arch::dbg("gfx ok\n");
    gui::init();

    arch::dbg("gui init\n");
    let mut splash = boot::Splash::new();
    arch::pic::init();
    drivers::pit::init();
    drivers::mouse::init();
    arch::wait_for_interrupt();
    splash.step("Starting kernel", 14, 140);
    splash.step("Memory manager ready", 30, 120);
    splash.step("Display initialised", 46, 120);
    splash.step("Input devices online", 62, 120);
    let net_ok = net::init();
    splash.step(if net_ok { "Network adapter online" } else { "No network adapter" }, 72, 120);
    let fs_state = fs::init();
    splash.step(&alloc::format!("Filesystem: {}", fs_state), 80, 160);

    let mut desk = gui::desktop::Desktop::new();
    splash.step("Starting desktop", 100, 200);

    arch::dbg("desktop created\n");
    desk.first_frame();
    arch::dbg("first frame\n");
    let (sw, wh) = desk.screen_size();
    let m = (sw / 40).clamp(12, 48);
    let tw = (sw - 3 * m) * 11 / 20;
    let nw = sw - 3 * m - tw;
    let th = wh * 62 / 100;
    desk.open_rect(gui::app::AppKind::Terminal, Some(alloc::string::String::from("zfetch")), gfx::Rect::new(m, m, tw, th));
    desk.open_rect(gui::app::AppKind::Notes, Some(alloc::string::String::from("/home/guest/welcome.txt")), gfx::Rect::new(sw - m - nw, m + wh * 12 / 100, nw, wh * 62 / 100));
    desk.run()
}
