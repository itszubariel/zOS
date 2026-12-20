use super::{acpi, apic};
use crate::drivers::pit;
use alloc::vec::Vec;
use core::arch::global_asm;
use core::ptr::write_volatile;
use core::sync::atomic::{AtomicU32, AtomicUsize, Ordering};

pub const MAX_CPUS: usize = 16;
const STACK: usize = 64 * 1024;
const TRAMP: usize = 0x8000;

global_asm!(
    r#"
.section .rodata
.balign 16
.global ap_tramp_start
.global ap_tramp_end
ap_tramp_start:
.code16
    cli
    cld
    xor ax, ax
    mov ds, ax
    lgdt [AP_GDTP]
    mov eax, cr0
    or eax, 1
    mov cr0, eax
    .byte 0xEA
    .word 0x8000 + (ap_pm - ap_tramp_start)
    .word 0x08
.code32
ap_pm:
    mov ax, 0x10
    mov ds, ax
    mov es, ax
    mov ss, ax
    mov eax, cr4
    or eax, 0x20
    mov cr4, eax
    mov eax, [AP_CR3]
    mov cr3, eax
    mov ecx, 0xC0000080
    rdmsr
    or eax, 0x100
    wrmsr
    mov eax, cr0
    or eax, 0x80000001
    mov cr0, eax
    .byte 0xEA
    .long 0x8000 + (ap_lm - ap_tramp_start)
    .word 0x18
.code64
ap_lm:
    mov ax, 0x10
    mov ds, ax
    mov es, ax
    mov ss, ax
    xor eax, eax
    mov fs, ax
    mov gs, ax
    mov rsp, [AP_STACK]
    mov rdi, [AP_INDEX]
    mov rax, [AP_ENTRY]
    call rax
1:
    hlt
    jmp 1b
.balign 8
ap_gdt:
    .quad 0
    .quad 0x00CF9A000000FFFF
    .quad 0x00CF92000000FFFF
    .quad 0x00AF9A000000FFFF
ap_gdt_ptr:
    .word ap_gdt_ptr - ap_gdt - 1
    .long 0x8000 + (ap_gdt - ap_tramp_start)
.balign 8
.global ap_cr3
ap_cr3: .quad 0
ap_stack: .quad 0
ap_index: .quad 0
ap_entry: .quad 0
ap_tramp_end:
.code64
.section .text
.set AP_GDTP, 0x8000 + (ap_gdt_ptr - ap_tramp_start)
.set AP_CR3, 0x8000 + (ap_cr3 - ap_tramp_start)
.set AP_STACK, 0x8000 + (ap_stack - ap_tramp_start)
.set AP_INDEX, 0x8000 + (ap_index - ap_tramp_start)
.set AP_ENTRY, 0x8000 + (ap_entry - ap_tramp_start)
"#
);

unsafe extern "C" {
    static ap_tramp_start: u8;
    static ap_tramp_end: u8;
}

#[repr(align(16))]
struct Stacks([[u8; STACK]; MAX_CPUS]);
static mut STACKS: Stacks = Stacks([[0; STACK]; MAX_CPUS]);

static ONLINE: AtomicU32 = AtomicU32::new(1);
static JOB: AtomicUsize = AtomicUsize::new(0);
static JOB_GEN: AtomicU32 = AtomicU32::new(0);
static JOB_DONE: AtomicU32 = AtomicU32::new(0);
static JOB_COUNT: AtomicU32 = AtomicU32::new(1);
static RESULTS: [AtomicUsize; MAX_CPUS] = [const { AtomicUsize::new(0) }; MAX_CPUS];

static mut TOTAL: usize = 1;
static mut APIC_IDS: [u8; MAX_CPUS] = [0; MAX_CPUS];

pub type Job = fn(core: usize, cores: usize) -> usize;

pub fn cores() -> usize {
    ONLINE.load(Ordering::Relaxed) as usize
}

pub fn detected() -> usize {
    unsafe { TOTAL }
}

pub fn apic_id(core: usize) -> u8 {
    unsafe { APIC_IDS[core.min(MAX_CPUS - 1)] }
}

fn rd_cr3() -> u64 {
    let v: u64;
    unsafe { core::arch::asm!("mov {}, cr3", out(reg) v, options(nomem, nostack)) };
    v
}

fn delay_ms(ms: u64) {
    let t = pit::ms() + ms + 1;
    while pit::ms() < t {
        core::hint::spin_loop();
    }
}

pub fn init() -> usize {
    if !apic::present() {
        return 1;
    }
    let Some(madt) = acpi::madt() else { return 1 };
    let usable: Vec<acpi::Cpu> = madt.cpus.iter().copied().filter(|c| c.enabled).collect();
    unsafe { TOTAL = usable.len().clamp(1, MAX_CPUS) };
    apic::init(madt.lapic_addr as usize);
    let bsp = apic::id();
    unsafe { APIC_IDS[0] = bsp };
    if usable.len() < 2 {
        return 1;
    }
    unsafe {
        let len = (&raw const ap_tramp_end as usize) - (&raw const ap_tramp_start as usize);
        if len > 4096 {
            return 1;
        }
        core::ptr::copy_nonoverlapping(&raw const ap_tramp_start, TRAMP as *mut u8, len);
    }
    let base = &raw const ap_tramp_start as usize;
    let slot = |name_off: usize| (TRAMP + name_off) as *mut u64;
    let end = &raw const ap_tramp_end as usize;
    let tail = end - base;
    let cr3_slot = slot(tail - 32);
    let stack_slot = slot(tail - 24);
    let index_slot = slot(tail - 16);
    let entry_slot = slot(tail - 8);
    let mut next = 1usize;
    for cpu in usable.iter().filter(|c| c.apic_id != bsp).take(MAX_CPUS - 1) {
        unsafe {
            write_volatile(cr3_slot, rd_cr3());
            write_volatile(stack_slot, (&raw mut STACKS as usize + (next + 1) * STACK - 16) as u64);
            write_volatile(index_slot, next as u64);
            write_volatile(entry_slot, ap_entry as usize as u64);
            APIC_IDS[next] = cpu.apic_id;
        }
        let before = ONLINE.load(Ordering::SeqCst);
        apic::send_init(cpu.apic_id);
        delay_ms(10);
        apic::send_sipi(cpu.apic_id, (TRAMP >> 12) as u8);
        delay_ms(2);
        if ONLINE.load(Ordering::SeqCst) == before {
            apic::send_sipi(cpu.apic_id, (TRAMP >> 12) as u8);
        }
        let t = pit::ms() + 200;
        while ONLINE.load(Ordering::SeqCst) == before && pit::ms() < t {
            core::hint::spin_loop();
        }
        if ONLINE.load(Ordering::SeqCst) != before {
            next += 1;
        }
    }
    cores()
}

extern "C" fn ap_entry(index: usize) -> ! {
    super::gdt::load_on_ap();
    super::idt::load_on_ap();
    apic::enable();
    let mut seen = JOB_GEN.load(Ordering::SeqCst);
    ONLINE.fetch_add(1, Ordering::SeqCst);
    loop {
        let g = JOB_GEN.load(Ordering::Acquire);
        if g != seen {
            seen = g;
            if index < JOB_COUNT.load(Ordering::Acquire) as usize {
                let f: Job = unsafe { core::mem::transmute(JOB.load(Ordering::Acquire)) };
                let r = f(index, JOB_COUNT.load(Ordering::Acquire) as usize);
                RESULTS[index].store(r, Ordering::Release);
                JOB_DONE.fetch_add(1, Ordering::AcqRel);
            }
        }
        core::hint::spin_loop();
    }
}

pub fn run(job: Job, use_cores: usize) -> Vec<usize> {
    let n = use_cores.clamp(1, cores());
    JOB_DONE.store(0, Ordering::SeqCst);
    JOB_COUNT.store(n as u32, Ordering::SeqCst);
    JOB.store(job as usize, Ordering::SeqCst);
    JOB_GEN.fetch_add(1, Ordering::SeqCst);
    let mine = job(0, n);
    RESULTS[0].store(mine, Ordering::Release);
    while (JOB_DONE.load(Ordering::Acquire) as usize) < n - 1 {
        core::hint::spin_loop();
    }
    (0..n).map(|i| RESULTS[i].load(Ordering::Acquire)).collect()
}
