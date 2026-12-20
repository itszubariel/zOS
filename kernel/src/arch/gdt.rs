use core::arch::asm;
use core::mem::size_of;

#[repr(C, packed)]
struct Tss {
    _r0: u32,
    rsp: [u64; 3],
    _r1: u64,
    ist: [u64; 7],
    _r2: u64,
    _r3: u16,
    iomap: u16,
}

#[repr(C, packed)]
struct GdtPtr {
    limit: u16,
    base: u64,
}

static mut TSS: Tss = Tss { _r0: 0, rsp: [0; 3], _r1: 0, ist: [0; 7], _r2: 0, _r3: 0, iomap: 104 };
static mut GDT: [u64; 7] = [0; 7];

pub const USER_SS: u16 = 0x2B;
pub const USER_CS: u16 = 0x33;

pub fn set_rsp0(v: u64) {
    unsafe { (*&raw mut TSS).rsp[0] = v };
}
#[repr(align(16))]
struct Stack([u8; 32768]);
static mut DF_STACK: Stack = Stack([0; 32768]);

pub fn init() {
    unsafe {
        let top = (&raw const DF_STACK as u64) + 32768;
        (*&raw mut TSS).ist[0] = top;
        let base = &raw const TSS as u64;
        let limit = (size_of::<Tss>() - 1) as u64;
        let low =
            (limit & 0xffff) |
            ((base & 0xff_ffff) << 16) |
            (0x89u64 << 40) |
            (((limit >> 16) & 0xf) << 48) |
            (((base >> 24) & 0xff) << 56);
        let g = &raw mut GDT;
        (*g)[0] = 0;
        (*g)[1] = (1 << 43) | (1 << 44) | (1 << 47) | (1 << 53);
        (*g)[2] = (1 << 41) | (1 << 44) | (1 << 47);
        (*g)[3] = low;
        (*g)[4] = base >> 32;
        (*g)[5] = (1 << 41) | (1 << 44) | (1 << 47) | (3 << 45);
        (*g)[6] = (1 << 43) | (1 << 44) | (1 << 47) | (1 << 53) | (3 << 45);
        let ptr = GdtPtr { limit: (7 * 8 - 1) as u16, base: g as u64 };
        asm!(
            "lgdt [{p}]",
            "push 0x08",
            "lea {t}, [rip + 2f]",
            "push {t}",
            "retfq",
            "2:",
            "mov ax, 0x10",
            "mov ds, ax",
            "mov es, ax",
            "mov ss, ax",
            "xor eax, eax",
            "mov fs, ax",
            "mov gs, ax",
            "mov ax, 0x18",
            "ltr ax",
            p = in(reg) &ptr,
            t = out(reg) _,
            out("rax") _,
        );
    }
}

pub fn load_on_ap() {
    unsafe {
        let ptr = GdtPtr { limit: (7 * 8 - 1) as u16, base: &raw mut GDT as u64 };
        asm!(
            "lgdt [{p}]",
            "push 0x08",
            "lea {t}, [rip + 2f]",
            "push {t}",
            "retfq",
            "2:",
            "mov ax, 0x10",
            "mov ds, ax",
            "mov es, ax",
            "mov ss, ax",
            "xor eax, eax",
            "mov fs, ax",
            "mov gs, ax",
            p = in(reg) &ptr,
            t = out(reg) _,
            out("rax") _,
        );
    }
}
