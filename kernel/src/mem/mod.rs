pub mod heap;
pub mod multiboot;

static RAM: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
pub fn set_ram_bytes(n: u64) {
    RAM.store(n, core::sync::atomic::Ordering::Relaxed);
}
pub fn ram_bytes() -> u64 {
    RAM.load(core::sync::atomic::Ordering::Relaxed)
}

static RSDT: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
static XSDT: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
pub fn set_acpi(rsdt: u64, xsdt: u64) {
    RSDT.store(rsdt, core::sync::atomic::Ordering::Relaxed);
    XSDT.store(xsdt, core::sync::atomic::Ordering::Relaxed);
}
pub fn acpi_roots() -> (u64, u64) {
    (RSDT.load(core::sync::atomic::Ordering::Relaxed), XSDT.load(core::sync::atomic::Ordering::Relaxed))
}
