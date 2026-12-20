use core::alloc::{GlobalAlloc, Layout};
use core::cell::UnsafeCell;
use core::ptr;
use core::sync::atomic::{AtomicBool, Ordering};

pub const HEAP_SIZE: usize = 96 * 1024 * 1024;

#[repr(align(4096))]
struct HeapMem([u8; HEAP_SIZE]);
static mut HEAP_MEM: HeapMem = HeapMem([0; HEAP_SIZE]);

#[repr(C)]
struct Node {
    size: usize,
    next: *mut Node,
}
const NODE: usize = core::mem::size_of::<Node>();

pub struct Heap {
    head: UnsafeCell<Node>,
    used: UnsafeCell<usize>,
    lock: AtomicBool,
}
unsafe impl Sync for Heap {}

#[global_allocator]
pub static ALLOCATOR: Heap =
    Heap { head: UnsafeCell::new(Node { size: 0, next: ptr::null_mut() }), used: UnsafeCell::new(0), lock: AtomicBool::new(false) };

fn adjust(layout: Layout) -> (usize, usize) {
    let align = layout.align().max(16);
    let size = (layout.size().max(NODE) + 15) & !15;
    (size, align)
}

impl Heap {
    fn acquire(&self) -> bool {
        let flags: u64;
        unsafe { core::arch::asm!("pushfq", "pop {}", "cli", out(reg) flags) };
        while self.lock.compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed).is_err() {
            core::hint::spin_loop();
        }
        flags & 0x200 != 0
    }

    fn release(&self, irq: bool) {
        self.lock.store(false, Ordering::Release);
        if irq {
            unsafe { core::arch::asm!("sti") };
        }
    }

    pub fn init(&self) {
        unsafe {
            let start = (&raw mut HEAP_MEM) as usize;
            let n = start as *mut Node;
            (*n).size = HEAP_SIZE;
            (*n).next = ptr::null_mut();
            (*self.head.get()).next = n;
        }
    }
    pub fn used(&self) -> usize {
        unsafe { *self.used.get() }
    }
}

unsafe impl GlobalAlloc for Heap {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let irq = self.acquire();
        let r = unsafe { self.alloc_inner(layout) };
        self.release(irq);
        r
    }

    unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {
        let irq = self.acquire();
        unsafe { self.dealloc_inner(p, layout) };
        self.release(irq);
    }
}

impl Heap {
    unsafe fn alloc_inner(&self, layout: Layout) -> *mut u8 {
        unsafe {
            let (size, align) = adjust(layout);
            let mut prev: *mut Node = self.head.get();
            while !(*prev).next.is_null() {
                let cur = (*prev).next;
                let start = cur as usize;
                let end = start + (*cur).size;
                let a = (start + align - 1) & !(align - 1);
                let a_end = a + size;
                if a_end <= end {
                    let front = a - start;
                    let back = end - a_end;
                    match (front > 0, back > 0) {
                        (true, true) => {
                            (*cur).size = front;
                            let n = a_end as *mut Node;
                            (*n).size = back;
                            (*n).next = (*cur).next;
                            (*cur).next = n;
                        }
                        (true, false) => (*cur).size = front,
                        (false, true) => {
                            let n = a_end as *mut Node;
                            (*n).size = back;
                            (*n).next = (*cur).next;
                            (*prev).next = n;
                        }
                        (false, false) => (*prev).next = (*cur).next,
                    }
                    *self.used.get() += size;
                    return a as *mut u8;
                }
                prev = cur;
            }
            ptr::null_mut()
        }
    }

    unsafe fn dealloc_inner(&self, p: *mut u8, layout: Layout) {
        unsafe {
            let (size, _) = adjust(layout);
            let addr = p as usize;
            *self.used.get() -= size;
            let mut prev: *mut Node = self.head.get();
            while !(*prev).next.is_null() && ((*prev).next as usize) < addr {
                prev = (*prev).next;
            }
            let n = addr as *mut Node;
            (*n).size = size;
            (*n).next = (*prev).next;
            (*prev).next = n;
            if !(*n).next.is_null() && addr + (*n).size == (*n).next as usize {
                (*n).size += (*(*n).next).size;
                (*n).next = (*(*n).next).next;
            }
            if prev != self.head.get() && (prev as usize) + (*prev).size == addr {
                (*prev).size += (*n).size;
                (*prev).next = (*n).next;
            }
        }
    }
}
