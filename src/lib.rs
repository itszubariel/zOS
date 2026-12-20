#![no_std]
#![allow(static_mut_refs, clippy::missing_safety_doc)]

extern crate alloc;

pub mod boot;
pub mod panic;

use alloc::boxed::Box;
use alloc::string::String;
use kernel::{arch, drivers, fs, mem, proc};
use wm::app::{App, AppKind};

pub use kernel::VERSION;

fn make_app(kind: AppKind, arg: Option<String>) -> Box<dyn App> {
    match kind {
        AppKind::Browser => Box::new(browser::Browser::new(arg)),
        k => apps::create(k, arg).expect("unknown app"),
    }
}

fn poll() {
    net::poll();
    drivers::usb::poll();
    drivers::audio::poll();
    kernel::proc::schedule();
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
    mem::set_ram_bytes(info.ram_bytes);
    mem::set_acpi(info.rsdt, info.xsdt);
    arch::dbg("multiboot parsed\n");
    let fb = match info.fb {
        Some(fb) if fb.bpp == 32 || fb.bpp == 24 => fb,
        _ => vga_fatal("zOS needs a 24/32-bit linear framebuffer (GRUB gfxpayload)"),
    };
    arch::gdt::init();
    arch::idt::set_exception_hook(panic::exception);
    arch::idt::init();
    proc::init();
    arch::dbg("gdt+idt ok\n");
    gfx::init(fb);
    gfx::font::init();
    arch::dbg("gfx ok\n");
    wm::init();
    wm::set_app_factory(make_app);
    wm::set_poll_hook(poll);

    arch::dbg("gui init\n");
    let mut splash = boot::Splash::new();
    arch::pic::init();
    drivers::pit::init();
    drivers::mouse::init();
    arch::wait_for_interrupt();
    let cores = arch::smp::init();
    splash.step("Starting kernel", 14, 140);
    splash.step(&if cores > 1 { alloc::format!("Memory manager ready ({} CPU cores)", cores) } else { String::from("Memory manager ready") }, 30, 120);
    splash.step("Display initialised", 46, 120);
    let usb_n = drivers::usb::init();
    splash.step(&if usb_n > 0 { alloc::format!("Input devices online (USB: {})", usb_n) } else { String::from("Input devices online") }, 62, 120);
    let audio_ok = drivers::audio::init();
    if audio_ok {
        splash.step("Sound card online", 70, 80);
    }
    let net_ok = net::init();
    splash.step(if net_ok { "Network adapter online" } else { "No network adapter" }, 72, 120);
    let disks = drivers::block::scan();
    let volumes = if disks > 0 { fs::mount::scan() } else { 0 };
    if disks > 0 {
        splash.step(&alloc::format!("Disks: {}, volumes mounted: {}", disks, volumes), 76, 120);
    }
    let fs_state = fs::init();
    splash.step(&alloc::format!("Filesystem: {}", fs_state), 80, 160);

    let mut desk = wm::desktop::Desktop::new();
    splash.step("Starting desktop", 100, 200);

    arch::dbg("desktop created\n");
    desk.first_frame();
    if audio_ok {
        drivers::audio::chime();
    }
    arch::dbg("first frame\n");
    let (sw, wh) = desk.screen_size();
    let m = (sw / 40).clamp(12, 48);
    let tw = (sw - 3 * m) * 11 / 20;
    let nw = sw - 3 * m - tw;
    let th = wh * 62 / 100;
    desk.open_rect(wm::app::AppKind::Terminal, Some(alloc::string::String::from("zfetch")), gfx::Rect::new(m, m, tw, th));
    desk.open_rect(wm::app::AppKind::Notes, Some(alloc::string::String::from("/home/guest/welcome.txt")), gfx::Rect::new(sw - m - nw, m + wh * 12 / 100, nw, wh * 62 / 100));
    desk.run()
}
