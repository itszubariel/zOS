#![no_std]
#![no_main]

use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use ulib::println;

static USR1: AtomicU32 = AtomicU32::new(0);
static STOP: AtomicBool = AtomicBool::new(false);

extern "C" fn on_usr1(_: i32) {
    USR1.fetch_add(1, Ordering::SeqCst);
}

extern "C" fn on_int(_: i32) {
    STOP.store(true, Ordering::SeqCst);
}

#[unsafe(no_mangle)]
pub fn main(args: &[&str]) -> i32 {
    ulib::on_signal(ulib::SIGUSR1, on_usr1);
    ulib::on_signal(ulib::SIGINT, on_int);
    println!("sigtest: pid {}", ulib::getpid());
    if args.len() > 1 && args[1] == "child" {
        let parent = ulib::getpid();
        let pid = ulib::fork();
        if pid == 0 {
            ulib::kill(parent, ulib::SIGUSR1);
            ulib::sleep_ms(30);
            ulib::kill(parent, ulib::SIGUSR1);
            ulib::exit(7);
        }
        let r = ulib::wait(pid);
        println!("child {} reaped, status {:?}", pid, r.map(|x| x.1));
        let mut waited = 0;
        while USR1.load(Ordering::SeqCst) < 2 && waited < 40 {
            ulib::sleep_ms(10);
            waited += 1;
        }
        println!("SIGUSR1 handler ran {} times", USR1.load(Ordering::SeqCst));
        return 0;
    }
    println!("waiting; press Ctrl+C");
    let mut last = 0;
    while !STOP.load(Ordering::SeqCst) {
        ulib::sleep_ms(50);
        let n = USR1.load(Ordering::SeqCst);
        if n != last {
            println!("got SIGUSR1 ({})", n);
            last = n;
        }
    }
    println!("caught SIGINT, leaving with status 3");
    3
}
