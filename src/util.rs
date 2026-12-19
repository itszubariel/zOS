use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicUsize, Ordering};

pub struct Global<T>(UnsafeCell<Option<T>>);
unsafe impl<T> Sync for Global<T> {}

impl<T> Global<T> {
    pub const fn new() -> Self {
        Global(UnsafeCell::new(None))
    }
    pub fn set(&self, v: T) {
        unsafe { *self.0.get() = Some(v) }
    }
    pub fn is_set(&self) -> bool {
        unsafe { (*self.0.get()).is_some() }
    }
    #[allow(clippy::mut_from_ref)]
    pub fn get(&self) -> &mut T {
        unsafe { (*self.0.get()).as_mut().expect("global used before init") }
    }
}

pub struct Ring<T: Copy, const N: usize> {
    buf: UnsafeCell<[Option<T>; N]>,
    head: AtomicUsize,
    tail: AtomicUsize,
}
unsafe impl<T: Copy, const N: usize> Sync for Ring<T, N> {}

impl<T: Copy, const N: usize> Ring<T, N> {
    pub const fn new() -> Self {
        Ring { buf: UnsafeCell::new([None; N]), head: AtomicUsize::new(0), tail: AtomicUsize::new(0) }
    }
    pub fn push(&self, v: T) {
        let h = self.head.load(Ordering::Relaxed);
        let n = (h + 1) % N;
        if n == self.tail.load(Ordering::Acquire) {
            return;
        }
        unsafe { (*self.buf.get())[h] = Some(v) };
        self.head.store(n, Ordering::Release);
    }
    pub fn pop(&self) -> Option<T> {
        let t = self.tail.load(Ordering::Relaxed);
        if t == self.head.load(Ordering::Acquire) {
            return None;
        }
        let v = unsafe { (*self.buf.get())[t].take() };
        self.tail.store((t + 1) % N, Ordering::Release);
        v
    }
}

pub fn isqrt(n: u32) -> u32 {
    if n < 2 {
        return n;
    }
    let mut x = n;
    let mut y = (x + 1) / 2;
    while y < x {
        x = y;
        y = (x + n / x) / 2;
    }
    x
}

pub fn sin256(a: i32) -> i32 {
    let a = a & 255;
    let (x, sign) = if a < 128 { (a, 1) } else { (a - 128, -1) };
    sign * (x * (128 - x) * 256 / (64 * 64) ).min(256)
}
pub fn cos256(a: i32) -> i32 {
    sin256(a + 64)
}

pub struct XorShift(pub u32);
impl XorShift {
    pub fn next(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }
}
