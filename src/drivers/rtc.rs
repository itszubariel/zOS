use crate::arch::{inb, outb};

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct DateTime {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub min: u8,
    pub sec: u8,
}

fn read(reg: u8) -> u8 {
    outb(0x70, reg);
    inb(0x71)
}

pub fn now() -> DateTime {
    while read(0x0A) & 0x80 != 0 {}
    let (mut s, mut m, mut h, mut d, mut mo, mut y) =
        (read(0), read(2), read(4), read(7), read(8), read(9));
    let b = read(0x0B);
    if b & 4 == 0 {
        let bcd = |v: u8| (v & 0x0f) + (v >> 4) * 10;
        let pm = h & 0x80;
        s = bcd(s); m = bcd(m); h = bcd(h & 0x7f) | pm; d = bcd(d); mo = bcd(mo); y = bcd(y);
    }
    if b & 2 == 0 && h & 0x80 != 0 {
        h = ((h & 0x7f) % 12) + 12;
    }
    DateTime { year: 2000 + y as u16, month: mo, day: d, hour: h, min: m, sec: s }
}

pub const MONTHS: [&str; 12] =
    ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
pub const DAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

pub fn weekday(y: u16, m: u8, d: u8) -> usize {
    let t = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let y = if m < 3 { y as i32 - 1 } else { y as i32 };
    ((y + y / 4 - y / 100 + y / 400 + t[(m as usize).clamp(1, 12) - 1] + d as i32) % 7) as usize
}
