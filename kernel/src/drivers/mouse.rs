use crate::arch::{inb, outb};
use crate::util::Ring;

#[derive(Clone, Copy)]
pub struct MouseEvent {
    pub dx: i32,
    pub dy: i32,
    pub wheel: i32,
    pub buttons: u8,
    pub abs: bool,
    pub ax: i32,
    pub ay: i32,
}

static QUEUE: Ring<MouseEvent, 256> = Ring::new();
static mut PKT: [u8; 4] = [0; 4];
static mut IDX: usize = 0;
static mut LEN: usize = 3;

fn wait_write() {
    for _ in 0..100_000 {
        if inb(0x64) & 2 == 0 {
            return;
        }
    }
}
fn wait_read() -> bool {
    for _ in 0..100_000 {
        if inb(0x64) & 1 != 0 {
            return true;
        }
    }
    false
}
fn write_dev(b: u8) -> u8 {
    wait_write();
    outb(0x64, 0xD4);
    wait_write();
    outb(0x60, b);
    if wait_read() { inb(0x60) } else { 0 }
}

pub fn init() {
    if inb(0x64) == 0xFF {
        return;
    }
    while inb(0x64) & 1 != 0 {
        inb(0x60);
    }
    wait_write();
    outb(0x64, 0xA8);
    wait_write();
    outb(0x64, 0x20);
    let mut status = if wait_read() { inb(0x60) } else { 0 };
    status |= 0x02;
    status &= !0x20;
    wait_write();
    outb(0x64, 0x60);
    wait_write();
    outb(0x60, status);

    write_dev(0xF6);
    for rate in [200u8, 100, 80] {
        write_dev(0xF3);
        write_dev(rate);
    }
    write_dev(0xF2);
    let id = if wait_read() { inb(0x60) } else { 0 };
    unsafe { LEN = if id == 3 || id == 4 { 4 } else { 3 }; }
    write_dev(0xF4);
}

pub fn on_irq() {
    while inb(0x64) != 0xFF && inb(0x64) & 0x21 == 0x21 {
        feed(inb(0x60));
    }
}

fn feed(b: u8) {
    unsafe {
        let pkt = &raw mut PKT;
        if IDX == 0 && b & 0x08 == 0 {
            return;
        }
        (*pkt)[IDX] = b;
        IDX += 1;
        if IDX < LEN {
            return;
        }
        IDX = 0;
        let p = *pkt;
        if p[0] & 0xC0 != 0 {
            return;
        }
        let dx = p[1] as i32 - (((p[0] as i32) << 4) & 0x100);
        let dy = p[2] as i32 - (((p[0] as i32) << 3) & 0x100);
        let wheel = if LEN == 4 { ((p[3] & 0x0f) as i8 as i32).wrapping_shl(0) } else { 0 };
        let wheel = if wheel > 7 { wheel - 16 } else { wheel };
        QUEUE.push(MouseEvent { dx, dy: -dy, wheel, buttons: p[0] & 7, abs: false, ax: 0, ay: 0 });
    }
}

pub fn inject(dx: i32, dy: i32, wheel: i32, buttons: u8) {
    QUEUE.push(MouseEvent { dx, dy, wheel, buttons, abs: false, ax: 0, ay: 0 });
}

pub fn inject_abs(ax: i32, ay: i32, wheel: i32, buttons: u8) {
    QUEUE.push(MouseEvent { dx: 0, dy: 0, wheel, buttons, abs: true, ax, ay });
}

pub fn pop() -> Option<MouseEvent> {
    QUEUE.pop()
}
