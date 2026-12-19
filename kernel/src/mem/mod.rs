pub mod heap;
pub mod multiboot;

static RAM: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
pub fn set_ram_bytes(n: u64) {
    RAM.store(n, core::sync::atomic::Ordering::Relaxed);
}
pub fn ram_bytes() -> u64 {
    RAM.load(core::sync::atomic::Ordering::Relaxed)
}
