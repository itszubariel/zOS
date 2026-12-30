use core::arch::{asm, global_asm};

#[repr(C)]
pub struct Frame {
    pub r15: u64, pub r14: u64, pub r13: u64, pub r12: u64,
    pub r11: u64, pub r10: u64, pub r9: u64, pub r8: u64,
    pub rdi: u64, pub rsi: u64, pub rbp: u64, pub rbx: u64,
    pub rdx: u64, pub rcx: u64, pub rax: u64,
    pub vec: u64, pub err: u64,
    pub rip: u64, pub cs: u64, pub rflags: u64, pub rsp: u64, pub ss: u64,
}

global_asm!(
    r#"
.macro ISR_NOERR n
isr\n:
    push 0
    push \n
    jmp isr_common
.endm
.macro ISR_ERR n
isr\n:
    push \n
    jmp isr_common
.endm

ISR_NOERR 0
ISR_NOERR 1
ISR_NOERR 2
ISR_NOERR 3
ISR_NOERR 4
ISR_NOERR 5
ISR_NOERR 6
ISR_NOERR 7
ISR_ERR   8
ISR_NOERR 9
ISR_ERR   10
ISR_ERR   11
ISR_ERR   12
ISR_ERR   13
ISR_ERR   14
ISR_NOERR 15
ISR_NOERR 16
ISR_ERR   17
ISR_NOERR 18
ISR_NOERR 19
ISR_NOERR 20
ISR_ERR   21
ISR_NOERR 22
ISR_NOERR 23
ISR_NOERR 24
ISR_NOERR 25
ISR_NOERR 26
ISR_NOERR 27
ISR_NOERR 28
ISR_ERR   29
ISR_ERR   30
ISR_NOERR 31
.irp n,32,33,34,35,36,37,38,39,40,41,42,43,44,45,46,47
ISR_NOERR \n
.endr
.global isr128
ISR_NOERR 128

isr_common:
    push rax
    push rcx
    push rdx
    push rbx
    push rbp
    push rsi
    push rdi
    push r8
    push r9
    push r10
    push r11
    push r12
    push r13
    push r14
    push r15
    mov rdi, rsp
    cld
    call isr_dispatch
    pop r15
    pop r14
    pop r13
    pop r12
    pop r11
    pop r10
    pop r9
    pop r8
    pop rdi
    pop rsi
    pop rbp
    pop rbx
    pop rdx
    pop rcx
    pop rax
    add rsp, 16
    iretq

.section .rodata
.balign 8
.global isr_table
isr_table:
.irp n,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31,32,33,34,35,36,37,38,39,40,41,42,43,44,45,46,47
    .quad isr\n
.endr
.section .text
"#
);

unsafe extern "C" {
    static isr_table: [u64; 48];
    fn isr128();
}

#[derive(Clone, Copy)]
#[repr(C)]
struct Entry {
    lo: u16,
    sel: u16,
    ist: u8,
    attr: u8,
    mid: u16,
    hi: u32,
    zero: u32,
}

#[repr(C, packed)]
struct IdtPtr {
    limit: u16,
    base: u64,
}

static mut IDT: [Entry; 256] = [Entry { lo: 0, sel: 0, ist: 0, attr: 0, mid: 0, hi: 0, zero: 0 }; 256];

pub fn init() {
    unsafe {
        let idt = &raw mut IDT;
        for i in 0..48 {
            let a = isr_table[i];
            (*idt)[i] = Entry {
                lo: a as u16,
                sel: 0x08,
                ist: if i == 8 { 1 } else { 0 },
                attr: 0x8E,
                mid: (a >> 16) as u16,
                hi: (a >> 32) as u32,
                zero: 0,
            };
        }
        let a = isr128 as usize as u64;
        (*idt)[0x80] = Entry { lo: a as u16, sel: 0x08, ist: 0, attr: 0xEE, mid: (a >> 16) as u16, hi: (a >> 32) as u32, zero: 0 };
        let ptr = IdtPtr { limit: (256 * 16 - 1) as u16, base: idt as u64 };
        asm!("lidt [{}]", in(reg) &ptr, options(readonly, nostack));
    }
}

static mut EXCEPTION_HOOK: Option<fn(&mut Frame) -> !> = None;
pub fn set_exception_hook(h: fn(&mut Frame) -> !) {
    unsafe { EXCEPTION_HOOK = Some(h) };
}

#[unsafe(no_mangle)]
extern "C" fn isr_dispatch(f: &mut Frame) {
    let v = f.vec as u8;
    if v == 0x80 {
        crate::proc::syscall::handle(f);
        return;
    }
    if v < 32 {
        if f.cs & 3 == 3 {
            crate::proc::fault(f);
        }
        match unsafe { EXCEPTION_HOOK } {
            Some(h) => h(f),
            None => loop {
                super::cli();
                unsafe { core::arch::asm!("hlt") };
            },
        }
    }
    let irq = v - 32;
    match irq {
        0 => crate::drivers::pit::on_tick(),
        1 => crate::drivers::keyboard::on_irq(),
        12 => crate::drivers::mouse::on_irq(),
        _ => {}
    }
    super::pic::eoi(irq);
    if irq == 0 && f.cs & 3 == 3 {
        crate::proc::preempt();
        crate::proc::deliver_signals(f);
    }
}

pub fn load_on_ap() {
    unsafe {
        let ptr = IdtPtr { limit: (256 * 16 - 1) as u16, base: &raw mut IDT as u64 };
        asm!("lidt [{}]", in(reg) &ptr, options(readonly, nostack));
    }
}
