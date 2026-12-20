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

