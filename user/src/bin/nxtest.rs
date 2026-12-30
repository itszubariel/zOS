#![no_std]
#![no_main]

extern crate alloc;

use ulib::println;

static mut DATA: [u8; 16] = [0; 16];

fn run(addr: *const u8) {
    unsafe {
        let f: extern "C" fn() = core::mem::transmute(addr);
        f();
    }
}

#[unsafe(no_mangle)]
pub fn main(args: &[&str]) -> i32 {
    let what = args.get(1).copied().unwrap_or("");
    match what {
        "stack" => {
            let mut code = [0xC3u8; 16];
            code[0] = 0xC3;
            println!("calling code on the stack");
            run(code.as_ptr());
        }
        "heap" => {
            let v = alloc::vec![0xC3u8; 16];
            println!("calling code on the heap");
            run(v.as_ptr());
        }
        "data" => {
            unsafe {
                DATA[0] = 0xC3;
                println!("calling code in .data");
                run((&raw const DATA) as *const u8);
            }
        }
        "text" => {
            println!("writing to the code");
            unsafe { (main as usize as *mut u8).write_volatile(0) };
        }
        "null" => {
            println!("reading address 0");
            unsafe { println!("{}", (0usize as *const u8).read_volatile()) };
        }
        "ok" => {
            println!("running a ret from real code");
            run(ret_fn as usize as *const u8);
        }
        _ => {
            println!("usage: nxtest stack|heap|data|text|null|ok");
            return 1;
        }
    }
    println!("survived");
    0
}

#[inline(never)]
extern "C" fn ret_fn() {}
