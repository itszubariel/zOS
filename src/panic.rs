use kernel::arch::idt::Frame;
use gfx::{self, rgb, Canvas};
use core::fmt::Write;
use core::panic::PanicInfo;

struct Buf {
    d: [u8; 384],
    n: usize,
}
impl Write for Buf {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        for b in s.bytes() {
            if self.n < self.d.len() {
                self.d[self.n] = b;
                self.n += 1;
            }
        }
        Ok(())
    }
}
impl Buf {
    fn new() -> Buf {
        Buf { d: [0; 384], n: 0 }
    }
    fn s(&self) -> &str {
        core::str::from_utf8(&self.d[..self.n]).unwrap_or("?")
    }
}

static FONT: &[u8] = include_bytes!("../gfx/src/font.bin");

fn txt(c: &Canvas, x: i32, y: i32, s: &str, col: u32) {
    for (n, b) in s.bytes().enumerate() {
        let i = if (32..=126).contains(&b) { b - 32 } else { b'?' - 32 } as usize;
        for j in 0..16 {
            let row = FONT[i * 16 + j];
            for k in 0..8 {
                if row & (0x80 >> k) != 0 {
                    c.pixel(x + n as i32 * 8 + k, y + j as i32, col);
                }
            }
        }
    }
}
fn txt_b(c: &Canvas, x: i32, y: i32, s: &str, col: u32) {
    txt(c, x, y, s, col);
    txt(c, x + 1, y, s, col);
}

const EXC: [&str; 32] = [
    "Divide error", "Debug", "NMI", "Breakpoint", "Overflow", "Bound range", "Invalid opcode", "Device not available",
    "DOUBLE FAULT", "Coprocessor overrun", "Invalid TSS", "Segment not present", "Stack fault", "General protection fault",
    "Page fault", "Reserved", "x87 FP", "Alignment check", "Machine check", "SIMD FP", "Virtualization", "Reserved",
    "Reserved", "Reserved", "Reserved", "Reserved", "Reserved", "Reserved", "Reserved", "Reserved", "Security", "Reserved",
];

fn show(title: &str, detail: &str, regs: Option<&Frame>) -> ! {
    kernel::arch::cli();
    if let Some(c) = gfx::raw_screen_canvas() {
        c.fill(rgb(0, 0, 0));
        let (cx, cy) = (c.w / 2, c.h / 2);
        let (w, h) = (700, 420);
        let (x, y) = (cx - w / 2, cy - h / 2);
                c.fill_round(x, y, w, h, 16, rgb(10, 10, 10), 255);
        c.ring_round(x, y, w, h, 16, rgb(255, 255, 255), 160);
        c.circle(x + 52, y + 56, 26, rgb(255, 255, 255), 255);
        c.circle(x + 43, y + 49, 4, rgb(10, 10, 10), 255);
        c.circle(x + 61, y + 49, 4, rgb(10, 10, 10), 255);
        c.thick_line(x + 40, y + 72, x + 52, y + 65, 1, rgb(10, 10, 10));
        c.thick_line(x + 52, y + 65, x + 64, y + 72, 1, rgb(10, 10, 10));
        txt_b(&c, x + 100, y + 32, "KERNEL PANIC", rgb(255, 255, 255));
        txt(&c, x + 100, y + 54, title, rgb(235, 235, 235));
        txt(&c, x + 36, y + 100, "zOS ran into a problem it could not recover from.", rgb(150, 150, 150));
        let mut row = 0;
        let bytes = detail.as_bytes();
        let mut i = 0;
        while i < bytes.len() && row < 5 {
            let end = (i + 76).min(bytes.len());
            if let Ok(line) = core::str::from_utf8(&bytes[i..end]) {
                txt(&c, x + 36, y + 132 + row * 18, line, rgb(235, 235, 235));
            }
            i = end;
            row += 1;
        }
        if let Some(f) = regs {
            let mut b = Buf::new();
            let rows = [
                ("RIP", f.rip),
                ("RSP", f.rsp),
                ("RFLAGS", f.rflags),
                ("ERR", f.err),
                ("RAX", f.rax),
                ("RBX", f.rbx),
                ("RCX", f.rcx),
                ("RDX", f.rdx),
            ];
            for (i, (n, v)) in rows.iter().enumerate() {
                b.n = 0;
                let _ = write!(b, "{:<7}{:016x}", n, v);
                let (col_, row_) = (i / 4, i % 4);
                txt(&c, x + 36 + col_ as i32 * 320, y + 250 + row_ as i32 * 20, b.s(), rgb(190, 190, 190));
            }
            if f.vec == 14 {
                let cr2: u64;
                unsafe { core::arch::asm!("mov {}, cr2", out(reg) cr2) };
                b.n = 0;
                let _ = write!(b, "CR2    {:016x}  (faulting address)", cr2);
                txt(&c, x + 36, y + 336, b.s(), rgb(235, 235, 235));
            }
        }
        c.hspan(x + 36, y + h - 56, w - 72, 0xFFFFFF, 30);
        txt(&c, x + 36, y + h - 40, "Press any key to restart.", rgb(150, 150, 150));
    }
    while kernel::arch::inb(0x64) & 1 != 0 {
        kernel::arch::inb(0x60);
    }
    loop {
        if kernel::arch::inb(0x64) & 1 != 0 {
            let sc = kernel::arch::inb(0x60);
            if sc & 0x80 == 0 {
                kernel::arch::reboot();
            }
        }
        core::hint::spin_loop();
    }
}

pub fn exception(f: &mut Frame) -> ! {
    let name = EXC.get(f.vec as usize).copied().unwrap_or("Exception");
    let mut b = Buf::new();
    let _ = write!(b, "CPU exception {} (#{}) at {:#x}, error code {:#x}", name, f.vec, f.rip, f.err);
    show(name, b.s(), Some(f))
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    let mut b = Buf::new();
    let _ = write!(b, "{}", info.message());
    if let Some(l) = info.location() {
        let _ = write!(b, "  [{}:{}]", l.file(), l.line());
    }
    show("Rust panic", b.s(), None)
}
